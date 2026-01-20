use std::collections::HashMap;
use super::{BoundExpr, InnerBoundExpr, Function, InnerType, Scope, Program};

#[derive(Debug, PartialEq, Eq, Clone)]
enum Value {
	BuiltinStdout,
	BuiltinWrite,
	String(String),
	Stream,
	Function(Function<BoundExpr>)
}

fn execute_expr(expr: &BoundExpr, globals: &HashMap<String, Function<BoundExpr>>, locals: &HashMap<String, Value>) -> Result<Value, String> {
	match &**expr {
		InnerBoundExpr::Var(name, scope) => {
			if *scope == Scope::Local {
				Ok(locals.get(name).unwrap().clone())
			} else {
				let function = globals.get(name).unwrap();
				Ok(Value::Function(function.clone()))
			}
		},
		InnerBoundExpr::StringLit(lit) => Ok(Value::String(lit.to_string())),
		InnerBoundExpr::Call(callee, args) => {
			let callee_value = execute_expr(callee, globals, locals)?;
			if let Value::BuiltinWrite = callee_value {
				if args.len() < 2 {
					return Err("error: not enough arguments".to_string())
				}
				if args.len() > 2 {
					return Err("error: too many arguments".to_string())
				}
				let arg_value = execute_expr(&args[1], globals, locals)?;
				let Value::String(message) = arg_value else {
					return Err("error: expected string".to_string())
				};
				print!("{message}");
				return Ok(Value::Stream)
			}
			
			let Value::Function(Function{ params, rettype: _, body }) = callee_value else {
				return Err("error: call on non-function value".to_string())
			};
			if args.len() < params.len() {
				return Err("error: not enough arguments".to_string())
			}
			if args.len() > params.len() {
				return Err("error: too many arguments".to_string())
			}
			let mut new_locals = HashMap::new();
			for (arg, param) in args.iter().zip(params) {
				let arg_value = execute_expr(arg, globals, locals)?;
				new_locals.insert(param.0.to_string(), arg_value);
			}
			let body_value = execute_expr(&body, globals, &new_locals)?;
			Ok(body_value)
		},
		InnerBoundExpr::Let(_, val, expr) => {
			// Eval var even tough val may not be used*
			// /!\ produces side effects
			// (*and currently cannot)
			let _ = execute_expr(val, globals, locals)?;
			execute_expr(expr, globals, locals)
		}
	}
}

pub fn execute_program(program: Program<BoundExpr>) -> Result<(), String> {
	let Some(main) = program.functions.get("main") else {
		return Err("error: missing main function".to_string())
	};
	let nb_params = main.params.len();
	if nb_params < 2 {
		return Err(format!("error: main not enough parameters, found {nb_params}, expected 2"))
	}
	if nb_params > 2 {
		return Err(format!("error: main too many parameters, found {nb_params}, expected 2"))
	}
	if &*main.params[0].1 != &InnerType::Stream
		|| &*main.params[1].1 != &InnerType::Function(vec![Box::new(InnerType::Stream), Box::new(InnerType::String)], Box::new(InnerType::Stream))
		|| *main.rettype != InnerType::Stream
	{
		return Err("error: main has a non-conformant signature".to_string())
	}

	let globals = &program.functions;
	let mut locals = HashMap::new();
	locals.insert(
		main.params[0].0.clone(),
		Value::BuiltinStdout
	);
	locals.insert(
		main.params[1].0.clone(),
		Value::BuiltinWrite
	);
	execute_expr(&main.body, globals, &locals)?;
	Ok(())
}
