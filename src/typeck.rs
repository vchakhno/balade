use std::collections::HashMap;
use super::{BoundExpr, InnerBoundExpr, Type, InnerType, Program, Function, Scope};

fn infer_type(expr: &BoundExpr, globals: &HashMap<String, Function<BoundExpr>>, locals: &HashMap<String, Type>) -> Result<Type, String> {
	match &**expr {
		InnerBoundExpr::Var(name, scope) => {
			if scope == &Scope::Local {
				Ok(locals.get(name).unwrap().clone())
			} else {
				let function= globals.get(name).unwrap();
				let param_types = function.params.iter().map(|(_, ptype)| ptype.clone()).collect();
				let value_type = Box::new(InnerType::Function(param_types, function.rettype.clone()));
				Ok(value_type)
			}
		},
		InnerBoundExpr::StringLit(_) => Ok(Box::new(InnerType::String)),
		InnerBoundExpr::Call(callee, args) => {
			let callee_type = infer_type(callee, globals, locals)?;
			let InnerType::Function(param_types, ret_type) = *callee_type else {
				return Err("error: callee is not a function".to_string())
			};
			if args.len() < param_types.len() {
				return Err("error: not enough arguments".to_string())
			}
			if args.len() > param_types.len() {
				return Err("error: too many arguments".to_string())
			}
			for (arg, ptype) in args.iter().zip(param_types) {
				check_expr_type(arg, globals, locals, &ptype)?;
			}
			Ok(ret_type)
		},
		InnerBoundExpr::Let(_, val, expr) => {
			// Infer type of val to check coherency, but discard it since we cannot bind var yet
			let _ = infer_type(val, globals, locals)?;
			infer_type(expr, globals, locals)
		}
	}
}

fn check_expr_type(expr: &BoundExpr, globals: &HashMap<String, Function<BoundExpr>>, locals: &HashMap<String, Type>, expected_type: &Type) -> Result<(), String> {
	match &**expr {
		InnerBoundExpr::Var(name, scope) => {
			if scope == &Scope::Local {
				let var_type= locals.get(name).unwrap();
				if var_type == expected_type {
					Ok(())
				} else {
					Err(format!("error: expected {expected_type:?} but found {var_type:?}"))
				}
			} else {
				let function= globals.get(name).unwrap();
				let param_types = function.params.iter().map(|(_, ptype)| ptype.clone()).collect();
				let var_type = InnerType::Function(param_types, function.rettype.clone());
				if var_type == **expected_type {
					Ok(())
				} else {
					Err(format!("error: expected {expected_type:?} but found {var_type:?}"))
				}
			}
		},
		InnerBoundExpr::StringLit(_) => {
			if **expected_type == InnerType::String {
				Ok(())
			} else {
				Err(format!("error: expected {expected_type:?} but found String"))
			}
		},
		InnerBoundExpr::Call(callee, args) => {
			let callee_type = infer_type(callee, globals, locals)?;
			let InnerType::Function(param_types, ret_type) = *callee_type else {
				return Err("error: callee is not a function".to_string())
			};
			if args.len() < param_types.len() {
				return Err("error: not enough arguments".to_string())
			}
			if args.len() > param_types.len() {
				return Err("error: too many arguments".to_string())
			}
			for (arg, ptype) in args.iter().zip(param_types) {
				check_expr_type(arg, globals, locals, &ptype)?;
			}
			if ret_type == *expected_type {
				Ok(())
			} else {
				Err(format!("error: call returns {ret_type:?} instead of the expected {expected_type:?}"))
			}
		},
		InnerBoundExpr::Let(_, val, expr) => {
			// Infer type of val to check coherency, but discard it since we cannot bind var yet
			let _ = infer_type(val, globals, locals)?;
			check_expr_type(expr, globals, locals, expected_type)
		}
	}
}

pub fn check_types(program: &Program<BoundExpr>) -> Result<(), String> {
	let globals = &program.functions;
	for fundef in program.functions.values() {
		let locals = fundef.params.iter().map(|param| param.clone()).collect();
		check_expr_type(&fundef.body, &globals, &locals, &fundef.rettype)?;
	}
	Ok(())
}
