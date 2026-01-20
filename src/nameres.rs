use std::collections::HashMap;
use super::{Expr, InnerExpr, Type, Program, Function};

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Scope {
	Global,
	Local
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum InnerBoundExpr {
	Var(String, Scope),
	StringLit(String),
	Call(BoundExpr, Vec<BoundExpr>),
	Let(String, BoundExpr, BoundExpr)
}

pub type BoundExpr = Box<InnerBoundExpr>;


fn resolve_expr_names(expr: &Expr, globals: &[String], locals: &[(String, Type)]) -> Result<BoundExpr, String> {
	match &**expr {
		InnerExpr::Var(name) => {
			if locals.iter().find(|(local_name, _)| local_name == name).is_some() {
				return Ok(Box::new(InnerBoundExpr::Var(name.to_string(), Scope::Local)))
			}
			if globals.iter().find(|global_name| *global_name == name).is_some() {
				return Ok(Box::new(InnerBoundExpr::Var(name.to_string(), Scope::Global)))
			}
			Err(format!("error: no variable with name {name}"))
		},
		InnerExpr::StringLit(lit) => {
			Ok(Box::new(InnerBoundExpr::StringLit(lit.to_string())))
		},
		InnerExpr::Call(callee, args) => {
			let callee = resolve_expr_names(&callee, globals, locals)?;
			let mut resolved_args = Vec::new();
			for arg in args.iter() {
				let resolved_arg = resolve_expr_names(arg, globals, locals)?;
				resolved_args.push(resolved_arg);
			}
			Ok(Box::new(InnerBoundExpr::Call(callee, resolved_args)))
		},
		InnerExpr::Let(var, val, expr) => {
			let bound_val = resolve_expr_names(&val, globals, locals)?;
			let bound_expr = resolve_expr_names(&expr, globals, locals)?;
			Ok(Box::new(InnerBoundExpr::Let(var.to_string(), bound_val, bound_expr)))
		}
	}
}

pub fn resolve_names(program: Program<Expr>) -> Result<Program<BoundExpr>, String> {
	let mut resolved_functions = HashMap::new();
	let globals: Vec<String> = program.functions.iter().map(|(name, _)| name.to_string()).collect();
	for (fun_name, function) in program.functions.into_iter() {
		let locals = &function.params;
		let resolved_body = resolve_expr_names(&function.body, &globals, locals)?;
		resolved_functions.insert(fun_name, Function::<BoundExpr> {
			params: function.params,
			rettype: function.rettype,
			body: resolved_body,
		});
	}
	Ok(Program { functions: resolved_functions })
}
