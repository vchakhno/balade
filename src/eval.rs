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

struct Environment<'a> {
	globals: &'a HashMap<String, Function<BoundExpr>>,
	params: &'a HashMap<String, Value>,
	locals: Vec<(String, Value)>
}

fn execute_expr(expr: &BoundExpr, env: &mut Environment) -> Result<Value, String> {
	match &**expr {
		InnerBoundExpr::Var(name, scope) => {
			match scope {
				Scope::Local => {
					Ok(env.locals.iter().rev().find(|(local_name, _)| local_name == name).unwrap().1.clone())
				},
				Scope::Param => Ok(env.params.get(name).unwrap().clone()),
				Scope::Global => {
					let function = env.globals.get(name).unwrap();
					Ok(Value::Function(function.clone()))
				}
			}
		},
		InnerBoundExpr::StringLit(lit) => Ok(Value::String(lit.to_string())),
		InnerBoundExpr::Call(callee, args) => {
			let callee_value = execute_expr(callee, env)?;
			if let Value::BuiltinWrite = callee_value {
				if args.len() < 2 {
					return Err("error: not enough arguments".to_string())
				}
				if args.len() > 2 {
					return Err("error: too many arguments".to_string())
				}
				let arg_value = execute_expr(&args[1], env)?;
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
			let mut new_params = HashMap::new();
			for (arg, param) in args.iter().zip(params) {
				let arg_value = execute_expr(arg, env)?;
				new_params.insert(param.0.to_string(), arg_value);
			}
			let mut new_env = Environment { globals: env.globals, params: &new_params, locals: Vec::new() };
			let body_value = execute_expr(&body, &mut new_env)?;
			Ok(body_value)
		},
		InnerBoundExpr::Let(var, rhs, expr) => {
			// Eval var even tough it may not be used in expr
			// /!\ produces side effects
			let val = execute_expr(rhs, env)?;
			env.locals.push((var.to_string(), val));
			let expr_val = execute_expr(expr, env);
			env.locals.pop();
			expr_val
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
	let mut params = HashMap::new();
	params.insert(
		main.params[0].0.clone(),
		Value::BuiltinStdout
	);
	params.insert(
		main.params[1].0.clone(),
		Value::BuiltinWrite
	);
	let mut env = Environment { globals, params: &params, locals: Vec::new() };
	execute_expr(&main.body, &mut env)?;
	Ok(())
}
