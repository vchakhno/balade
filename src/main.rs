#![allow(dead_code)]
use std::{env, fs};

mod lexer;
use lexer::{tokenize, Token};

mod parser;
use parser::{parse_program, Expr, InnerExpr, ExprOrType, Type, InnerType, Program, FunTypeParam};

mod nameres;
use nameres::{
	BoundFunction,
	BoundType,
	BoundFunType,
	BoundParam,
	BoundProgram,
	BoundExpr,
	InnerBoundType,
	BoundFunTypeParam,
	resolve_names
};

mod typeck;
use typeck::{check_types};

// mod eval;
// use eval::{execute_program};

fn main() -> Result<(), String> {
	let file_path = env::args().nth(1).ok_or("error: missing source path argument")?;
	let contents = fs::read_to_string(file_path).map_err(|e| format!("error: bad path: {e}"))?;
	let tokens = tokenize(&contents);
	let program = parse_program(tokens).ok_or("error: invalid syntax")?;
	let bound_program = resolve_names(program)?;
	check_types(&bound_program)?;
	// execute_program(bound_program)?;
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn poly_id_nameres() -> Result<(), String> {
		let source = r#"
			fn poly-id(T: Type, value: T) -> T {
				value
			}

			fn main(stdout: Stream, write: Fn(String, Stream) -> Stream) -> Stream {
				let stdout = write(stdout, poly-id(String, "Polymorphic identity on String"));
				write(poly-id(Stream), "Polymorphic identity on Stream")
			}
		"#;
		let tokens = tokenize(source);
		let program = parse_program(tokens).ok_or("error: invalid syntax")?;
		let _ = resolve_names(program)?;
		Ok(())
	}

	#[test]
	fn poly_apply_nameres() -> Result<(), String> {
		let source = r#"
			fn poly-apply(T: Type, v: T, f: Fn(Type as T, T) -> T) -> T {
				f(T, v)
			}

			fn poly-id(T: Type, v: T) -> T {
				v
			}

			fn main(stdout: Stream, write: Fn(Stream, String) -> Stream) -> Stream {
				write(stdout, poly-apply(String, "hi from poly apply!\n", poly-id))
			}
		"#;
		let tokens = tokenize(source);
		let program = parse_program(tokens).ok_or("error: invalid syntax")?;
		let _ = resolve_names(program)?;
		Ok(())
	}
}