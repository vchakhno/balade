use std::collections::HashMap;
use super::{Expr, InnerExpr, ExprOrType, Type, InnerType, Program, FunTypeParam};

/// `Scope` refers to the scope a variable has been declared in
/// Local refers to let bindings.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Scope {
	Global,
	Param,
	Local
}

// `BoundExprOrType` is the bound variant of `ExprOrType`.
// That is, it represents a term in argument position.
// Name resolution transforms ambiguous terms to either type variables, variables, or marks them undeclared.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BoundExprOrType {
	Expr(BoundExpr),
	Type(BoundType),
}

/// `InnerBoundExpr` is the bound variant of `InnerExpr`.
/// All variables are bound, that is, they're associated to a specific scope (although not a specific declaration).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum InnerBoundExpr {
	Var(String, Scope),
	StringLit(String),
	Call(BoundExpr, Vec<BoundExprOrType>),
	Let(String, BoundExpr, BoundExpr)
}

pub type BoundExpr = Box<InnerBoundExpr>;

// `Scopes` refers to the variables declared in each scope.
// The scope is mutated whenever a new binding is introduced.
// Locals are divided into values and types.
// Note that local_types currently refer to types declared by type params in the function signature.
#[derive(Debug, PartialEq, Eq, Clone)]
struct Scopes<'a> {
	globals: &'a [String],
	params: &'a [BoundParam],
	locals: Vec<String>,
	local_types: Vec<String>
}

// `BoundFunTypeParam` is the bound variant of `FunTypeParam`.
// It represents the a parameter of a function type (and NOT a type param of a function), after name resolution
// Name resolution checks type names and binds builtin types.
// 
// `Param`` represents a normal parameter, `TypeParam` represents a type parameter
// (And not a parameter type!)
// The difference is that params in a function type do not have a name, only a type.
// While type parameters introduce a name, and are all of type `Type`, which doesn't need to be stored.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BoundFunTypeParam {
	Param(BoundType),
	TypeParam(String)
}

// `BoundFunType` is a function type whose param types and return types had their names resolved.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct BoundFunType {
	pub param_types: Vec<BoundFunTypeParam>,
	pub return_type: BoundType
}

// `InnerBoundType` is the bound variant of `InnerType`
// It represents a type whose names have been checked and in which builtin types are bound.
// Todo: add `Type` as a builtin type.
// Note that TypeName here refers to a type in the current context.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum InnerBoundType {
	String,
	Stream,
	TypeName(String),
	Function(BoundFunType)
}

pub type BoundType = Box<InnerBoundType>;

// `BoundParam` represents a bound param.
// It distinguishes between params and type params, because they're parsed separately,
// live in different contexts, and `Type` is not considered an actual type yet.
// The difference with normal params is that type names are checked.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum BoundParam {
	Param(String, BoundType),
	TypeParam(String)
}

// `BoundParams` represents a function's parameters, once the types names are checked.
pub struct BoundParams(Vec<BoundParam>);
// `TypeScope` represents a context in which newly declared types (from type parameters) are added.
// Type names are searched first from the type scope, then from the builtins.
// This typescope is used while parsing param types and return type.
// Then the function bodies use `Scopes` instead.
pub struct TypeScope(Vec<String>);

// Resolves names in call arguments, which could be ambiguous given a single identifier.
// For ambiguous terms, nameres assigns them a definite meaning (either expr or type).
fn resolve_expr_or_type_names(expr: &ExprOrType, scopes: &mut Scopes<'_>) -> Result<BoundExprOrType, String> {
	match &*expr {
		ExprOrType::Expr(expr) => Ok(BoundExprOrType::Expr(resolve_expr_names(&expr, scopes)?)),
		ExprOrType::Type(typ) => Ok(BoundExprOrType::Type(resolve_type_names(typ, &mut scopes.local_types)?)),
		ExprOrType::Ambiguous(name) => {
			if name == "String" {
				Ok(BoundExprOrType::Type(Box::new(InnerBoundType::String)))
			} else if name == "Stream" {
				Ok(BoundExprOrType::Type(Box::new(InnerBoundType::Stream)))
			} else if scopes.local_types.iter().rev().find(|tname| *tname == name).is_some() {
				Ok(BoundExprOrType::Type(Box::new(InnerBoundType::TypeName(name.to_string()))))
			} else {
				Ok(BoundExprOrType::Expr(resolve_expr_names(&Box::new(InnerExpr::Var(name.to_string())), scopes)?))
			}
		}
	}
}

fn resolve_expr_names(expr: &Expr, scopes: &mut Scopes<'_>) -> Result<BoundExpr, String> {
	match &**expr {
		InnerExpr::Var(name) => {
			if scopes.locals.iter().rev().find(|local_name| *local_name == name).is_some() {
				return Ok(Box::new(InnerBoundExpr::Var(name.to_string(), Scope::Local)))
			}
			if scopes.params.iter().find(|param| {
				let BoundParam::Param(pname, _) = param else { return false };
				pname == name
			}).is_some() {
				return Ok(Box::new(InnerBoundExpr::Var(name.to_string(), Scope::Param)))
			}
			if scopes.globals.iter().find(|global_name| *global_name == name).is_some() {
				return Ok(Box::new(InnerBoundExpr::Var(name.to_string(), Scope::Global)))
			}
			Err(format!("error: no variable with name {name}"))
		},
		InnerExpr::StringLit(lit) => {
			Ok(Box::new(InnerBoundExpr::StringLit(lit.to_string())))
		},
		InnerExpr::Call(callee, args) => {
			let callee = resolve_expr_names(&callee, scopes)?;
			let mut resolved_args = Vec::new();
			for arg in args.iter() {
				let resolved_arg = resolve_expr_or_type_names(arg, scopes)?;
				resolved_args.push(resolved_arg);
			}
			Ok(Box::new(InnerBoundExpr::Call(callee, resolved_args)))
		},
		InnerExpr::Let(var, val, expr) => {
			let bound_val = resolve_expr_names(&val, scopes)?;
			scopes.locals.push(var.to_string());
			let bound_expr = resolve_expr_names(&expr, scopes)?;
			scopes.locals.pop();
			Ok(Box::new(InnerBoundExpr::Let(var.to_string(), bound_val, bound_expr)))
		}
	}
}

fn resolve_type_names(typ: &Type, type_scope: &mut Vec<String>) -> Result<BoundType, String> {
	match &**typ {
		InnerType::TypeVar(name) => {
			if name == "String" {
				Ok(Box::new(InnerBoundType::String))
			} else if name == "Stream" {
				Ok(Box::new(InnerBoundType::Stream))
			} else if type_scope.iter().rev().find(|tname| *tname == name).is_some() {
				Ok(Box::new(InnerBoundType::TypeName(name.to_string())))
			} else {
				Err(format!("unknown type name: {name}"))?
			}
		}
		InnerType::Function(param_types, rettype) => {
			let mut bound_param_types = Vec::new();
			let mut new_type_params = 0;
			for param_type in param_types.into_iter() {
				if let FunTypeParam::TypeParam(name) = param_type {
					type_scope.push(name.to_string());
					new_type_params += 1;
					bound_param_types.push(BoundFunTypeParam::TypeParam(name.to_string()));
				} else if let FunTypeParam::Param(ptype) = param_type {
					let bound_ptype = resolve_type_names(&ptype, type_scope)?;
					bound_param_types.push(BoundFunTypeParam::Param(bound_ptype));
				}
			}
			let bound_rettype = resolve_type_names(&rettype, type_scope)?;
			type_scope.drain((type_scope.len() - new_type_params)..);
			let fun_type = BoundFunType { param_types: bound_param_types, return_type: bound_rettype };
			Ok(Box::new(InnerBoundType::Function(fun_type)))
		}
	}
}

pub fn resolve_function_params(params: &[(String, Type)]) -> Result<(BoundParams, TypeScope), String> {
	let mut bound_params = Vec::new();
	let mut type_scope = Vec::new();
	for (name, ptype) in params.into_iter() {
		if **ptype == InnerType::TypeVar("Type".to_string()) {
			type_scope.push(name.to_string());
			bound_params.push(BoundParam::TypeParam(name.to_string()));
		} else {
			let bound_ptype = resolve_type_names(ptype, &mut type_scope)?;
			bound_params.push(BoundParam::Param(name.to_string(), bound_ptype));
		}
	}
	Ok((BoundParams(bound_params), TypeScope(type_scope)))
}

// `BoundFunction` is the bound variant of `Function`.
// Param type names, return type names, variables and type names in the body are all checked.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct BoundFunction {
	pub params: Vec<BoundParam>,
	pub rettype: BoundType,
	pub body: BoundExpr
}

// `BoundProgram` is the bound variant of `Program`.
pub struct BoundProgram {
	pub functions: HashMap<String, BoundFunction>
}

pub fn resolve_names(program: Program<Expr>) -> Result<BoundProgram, String> {
	let mut resolved_functions = HashMap::new();
	let globals: Vec<String> = program.functions.iter().map(|(name, _)| name.to_string()).collect();
	for (fun_name, function) in program.functions.into_iter() {
		let (bound_params, mut type_scope) = resolve_function_params(&function.params)?;
		let bound_rettype = resolve_type_names(&function.rettype, &mut type_scope.0)?;
		let mut scopes = Scopes {globals: &globals, params: &bound_params.0, locals: Vec::new(), local_types: type_scope.0};
		let bound_body = resolve_expr_names(&function.body, &mut scopes)?;
		resolved_functions.insert(fun_name, BoundFunction {
			params: bound_params.0,
			rettype: bound_rettype,
			body: bound_body,
		});
	}
	Ok(BoundProgram { functions: resolved_functions })
}
