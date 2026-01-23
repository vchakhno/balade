#![allow(dead_code)]
use std::{env, fs};

mod lexer;
use lexer::{tokenize, Token};

mod parser;
use parser::{parse_program, /* Expr, InnerExpr, ExprOrType, Function, Type, InnerType, Program */};

// mod nameres;
// use nameres::{BoundExpr, InnerBoundExpr, Scope, resolve_names};

// mod typeck;
// use typeck::{check_types};

// mod eval;
// use eval::{execute_program};

fn main() -> Result<(), String> {
	let file_path = env::args().nth(1).ok_or("error: missing source path argument")?;
	let contents = fs::read_to_string(file_path).map_err(|e| format!("error: bad path: {e}"))?;
	let tokens = tokenize(&contents);
	let _ = parse_program(tokens).ok_or("error: invalid syntax")?;
	// let bound_program = resolve_names(program)?;
	// check_types(&bound_program)?;
	// execute_program(bound_program)?;
	Ok(())
}
