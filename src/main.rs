use std::{collections::HashMap, fmt::Debug};

#[derive(Debug, Clone, Copy)]
pub enum NumberRange {
    PositiveIntegers,
    NonNegativeIntegers,
    Integers,
}

#[derive(Debug, Clone, Copy)]
pub struct SolverRules {
    pub allow_equivalents: bool,
    pub allow_no_ops: bool,
    pub range: NumberRange,
    pub must_use_all_numbers: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

impl Operator {
    pub fn to_str(&self) -> &str {
        match self {
            Operator::Add => "+",
            Operator::Subtract => "-",
            Operator::Multiply => "*",
            Operator::Divide => "/",
        }
    }
}

#[derive(Clone, Copy)]
pub enum StackItem {
    Operator(Operator),
    Number(i32),
}

impl Debug for StackItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StackItem::Operator(op) => op.to_str().fmt(f),
            StackItem::Number(num) => num.fmt(f),
        }
    }
}

impl StackItem {
    pub fn from_operator(op: Operator) -> StackItem {
        StackItem::Operator(op)
    }

    pub fn from_number(n: i32) -> StackItem {
        StackItem::Number(n)
    }
}

#[derive(Debug, Clone)]
pub struct SolverState {
    pub stack: Vec<StackItem>,
    pub stack_values: Vec<i32>,
    pub unused_numbers: HashMap<i32, u32>,
}

impl SolverState {
    pub fn initial(numbers: Vec<i32>) -> SolverState {
        let mut numbers_map: HashMap<i32, u32> = HashMap::new();

        for n in numbers {
            numbers_map.insert(n, numbers_map.get(&n).unwrap_or(&0) + 1u32);
        }

        SolverState {
            stack: Vec::new(),
            stack_values: Vec::new(),
            unused_numbers: numbers_map,
        }
    }

    fn push_op(&self, op: Operator, value: i32) -> SolverState {
        let mut stack = self.stack.clone();
        stack.push(StackItem::from_operator(op));

        let mut stack_values = self.stack_values.clone();
        stack_values.pop();
        stack_values.pop();
        stack_values.push(value);

        SolverState {
            stack,
            stack_values,
            unused_numbers: self.unused_numbers.clone(),
        }
    }

    fn push_num(&self, num: i32) -> SolverState {
        let mut stack: Vec<StackItem> = self.stack.clone();
        stack.push(StackItem::from_number(num));

        let mut stack_values = self.stack_values.clone();
        stack_values.push(num);

        let mut c = self.unused_numbers.clone();
        let r = c.get(&num).unwrap_or(&0);

        if *r == 0 {
            panic!();
        } else if *r == 1 {
            c.remove(&num);
        } else {
            c.insert(num, *r - 1);
        }

        SolverState {
            stack,
            stack_values,
            unused_numbers: c,
        }
    }

    pub fn next_states(&self, rules: &SolverRules) -> Vec<SolverState> {
        let mut next: Vec<SolverState> = Vec::new();

        for (num, count) in &self.unused_numbers {
            if *count > 0 {
                next.push(self.push_num(*num));
            }
        }

        if self.stack_values.len() >= 2 {
            let x = self.stack_values.get(self.stack_values.len() - 2).unwrap();
            let y = self.stack_values.get(self.stack_values.len() - 1).unwrap();

            // Add
            loop {
                if x < y && !rules.allow_equivalents {
                    break;
                }
                if (*x == 0 || *y == 0) && !rules.allow_no_ops {
                    break;
                }

                next.push(self.push_op(Operator::Add, x + y));
                break;
            }

            // Subtract
            loop {
                let answer = x - y;

                if match rules.range {
                    NumberRange::Integers => false,
                    NumberRange::NonNegativeIntegers => answer < 0,
                    NumberRange::PositiveIntegers => answer < 1,
                } {
                    break;
                }

                if *y == 0 && !rules.allow_no_ops {
                    break;
                }

                next.push(self.push_op(Operator::Subtract, x - y));
                break;
            }

            // Multiply
            loop {
                if x < y && !rules.allow_equivalents {
                    break;
                }
                if (*x == 1 || *y == 1) && !rules.allow_no_ops {
                    break;
                }

                next.push(self.push_op(Operator::Multiply, x * y));
                break;
            }

            // Divide
            loop {
                if *y == 0 {
                    break;
                }
                if x % y != 0 {
                    break;
                }

                next.push(self.push_op(Operator::Divide, x / y));
                break;
            }
        }

        next
    }
}

fn solve(numbers: Vec<i32>, rules: &SolverRules) {
    let init: SolverState = SolverState::initial(numbers);
    let mut queue: Vec<SolverState> = Vec::from([init]);

    loop {
        if queue.is_empty() {
            break;
        }
        let state = queue.remove(0);

        if state.stack_values.len() == 1
            && (state.unused_numbers.is_empty() || !rules.must_use_all_numbers)
        {
            println!("{:?}", state);
        }

        let next_states = state.next_states(rules);
        queue.splice(0..0, next_states);
    }
}

fn main() {
    println!("Hello, world!");

    solve(
        Vec::from([7, 8, 5, 1, 1]),
        &SolverRules {
            allow_equivalents: false,
            allow_no_ops: false,
            range: NumberRange::PositiveIntegers,
            must_use_all_numbers: false,
        },
    );
}
