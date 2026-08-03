mod env;
mod evaluator;
mod lexer;
mod object;
mod parser;

use std::cell::RefCell;
use std::rc::Rc;

use env::Env;
use evaluator::eval;

fn main() {
    let mut env = Rc::new(RefCell::new(Env::new()));
    let program = "(
            (define sqr (lambda (r) (* r r)))
            (sqr 10)
        )";
    let result = eval(program, &mut env).unwrap();
    println!("@@@ {:?}", result);
}
