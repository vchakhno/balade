use std::collections::HashMap;
use super::{BoundExpr, InnerBoundExpr, Type, InnerType, Program, Function, Scope};

struct Context<'a> {
	globals: &'a HashMap<String, Function<BoundExpr>>,
	params: &'a HashMap<String, Type>,
	locals: Vec<(String, Type)>
}

fn infer_type(expr: &BoundExpr, context: &mut Context) -> Result<Type, String> {
	match &**expr {
		InnerBoundExpr::Var(name, scope) => {
			match scope {
				Scope::Local => {
					Ok(context.locals.iter().rev().find(|(local_name, _)| local_name == name).unwrap().1.clone())
				}
				Scope::Param => {
					Ok(context.params.get(name).unwrap().clone())
				}
				Scope::Global => {
					let function = context.globals.get(name).unwrap();
					let param_types = function.params.iter().map(|(_, ptype)| ptype.clone()).collect();
					let value_type = Box::new(InnerType::Function(param_types, function.rettype.clone()));
					Ok(value_type)
				}
			}
		},
		InnerBoundExpr::StringLit(_) => Ok(Box::new(InnerType::String)),
		InnerBoundExpr::Call(callee, args) => {
			let callee_type = infer_type(callee, context)?;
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
				check_expr_type(arg, context, &ptype)?;
			}
			Ok(ret_type)
		},
		InnerBoundExpr::Let(var, val, expr) => {
			// Infer type of val to check coherency, but discard it since we cannot bind var yet
			let val_type = infer_type(val, context)?;
			context.locals.push((var.to_string(), val_type));
			let expr_type = infer_type(expr, context);
			context.locals.pop();
			expr_type
		}
	}
}

fn check_expr_type(expr: &BoundExpr, context: &mut Context, expected_type: &Type) -> Result<(), String> {
	match &**expr {
		InnerBoundExpr::Var(name, scope) => {
			match scope {
				Scope::Local => {
					let var_type = context.locals.iter().rev().find(|(local_name, _)| local_name == name).unwrap().1.clone();
					if var_type == *expected_type {
						Ok(())
					} else {
						Err(format!("error: expected {expected_type:?} but found {var_type:?}"))
					}
				}
				Scope::Param => {
					let var_type = context.params.get(name).unwrap();
					if var_type == expected_type {
						Ok(())
					} else {
						Err(format!("error: expected {expected_type:?} but found {var_type:?}"))
					}
				}
				Scope::Global => {
					let function = context.globals.get(name).unwrap();
					let param_types = function.params.iter().map(|(_, ptype)| ptype.clone()).collect();
					let var_type = InnerType::Function(param_types, function.rettype.clone());
					if var_type == **expected_type {
						Ok(())
					} else {
						Err(format!("error: expected {expected_type:?} but found {var_type:?}"))
					}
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
			let callee_type = infer_type(callee, context)?;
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
				check_expr_type(arg, context, &ptype)?;
			}
			if ret_type == *expected_type {
				Ok(())
			} else {
				Err(format!("error: call returns {ret_type:?} instead of the expected {expected_type:?}"))
			}
		},
		InnerBoundExpr::Let(var, val, expr) => {
			let val_type = infer_type(val, context)?;
			context.locals.push((var.to_string(), val_type));
			check_expr_type(expr, context, expected_type)?;
			context.locals.pop();
			Ok(())
		}
	}
}

pub fn check_types(program: &Program<BoundExpr>) -> Result<(), String> {
	let globals = &program.functions;
	for fundef in program.functions.values() {
		let params = fundef.params.iter().map(|param| param.clone()).collect();
		let mut context = Context { globals: &globals, params: &params, locals: Vec::new() };
		check_expr_type(&fundef.body, &mut context, &fundef.rettype)?;
	}
	Ok(())
}
