use std::{collections::HashMap, iter::Peekable};
use super::Token;

/// `InnerExpr` represents an expression as it is parsed.
/// Variables may not exist and call arguments may be of the wrong arity or type.
#[derive(Debug, PartialEq, Eq)]
pub enum InnerExpr {
	Var(String),
	StringLit(String),
	Call(Expr, Vec<ExprOrType>),
	Let(String, Expr, Expr)
}

pub type Expr = Box<InnerExpr>;

/// `ExprOrType` represents terms that are arguments to a call, as they are parsed.
/// Because arguments can be either types (for type params) or expressions (for normal params),
/// both should be parsed.
/// Lone variables cannot be disambiguated by syntax alone and are thus ambigous, until nameres.
/// Variables may not exist and call arguments may be of the wrong arity or type.
#[derive(Debug, PartialEq, Eq)]
pub enum ExprOrType {
	Expr(Expr),
	Type(Type),
	Ambiguous(String),
}

/// `FunctionTypeParam` represents a param of a function type.
/// (And NOT the type param of a function)
/// Todo: change to a clearer name
/// Note that parameters in a function types do not have a name,
/// unless they're type parameters in which case their type is known to be Type
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum FunctionTypeParam {
	Param(Type),
	TypeParam(String)
}

/// `InnerType` represents a type as it is parsed.
/// TypeVar represents any type refered to by name.
/// This includes both types introduced by a type parameter, and builtin types.
/// Type variables may not be declared.
/// Todo: check unicity of type parameter names
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum InnerType {
	TypeVar(String),
	Function(Vec<FunctionTypeParam>, Type)
}

pub type Type = Box<InnerType>;

/// `Function` represents a function as it is parsed
/// Todo: check unicity of param names
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Function<Expr> {
	pub params: Vec<(String, Type)>,
	pub rettype: Type,
	pub body: Expr
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct FunctionDefinition<Expr> {
	name: String,
	function: Function<Expr>
}

pub struct Program<Expr> {
	pub functions: HashMap<String, Function<Expr>>
}

fn parse_let<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<Expr> {
	toks.next();
	let Token::Ident(var) = toks.next()? else { return None };
	toks.next_if_eq(&Token::Equal)?;
	let value = parse_expr(toks)?;
	toks.next_if_eq(&Token::Semicolon)?;
	let expr = parse_expr(toks)?;
	Some(Box::new(InnerExpr::Let(var, value, expr)))
}

fn parse_expr_or_type<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<ExprOrType> {
	if Token::Ident("Fn".to_string()) == *toks.peek()? {
		return Some(ExprOrType::Type(parse_type(toks)?));
	}
	if let Token::StringLit(lit) = toks.peek()? {
		let lit = lit.to_string();
		toks.next();
		return Some(ExprOrType::Expr(Box::new(InnerExpr::StringLit(lit))));
	}
	let Token::Ident(var) = toks.peek()? else { return None };
	let var = var.to_string();
	if var == "let" {
		return Some(ExprOrType::Expr(parse_let(toks)?));
	}
	toks.next();
	if toks.next_if_eq(&Token::OParen).is_none() {
		return Some(ExprOrType::Ambiguous(var));
	}
	let callee = Box::new(InnerExpr::Var(var));
	let mut args = Vec::new();
	// '(' [ expr ( ',' expr )* ] ')'
	if toks.peek()? != &Token::CParen {
		let arg = parse_expr_or_type(toks)?;
		args.push(arg);
		while toks.peek()? != &Token::CParen {
			toks.next_if_eq(&Token::Comma)?;
			let arg = parse_expr_or_type(toks)?;
			args.push(arg);
		}
	}
	toks.next_if_eq(&Token::CParen)?;
	Some(ExprOrType::Expr(Box::new(InnerExpr::Call(callee, args))))
}

fn parse_expr<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<Expr> {
	if let Token::StringLit(lit) = toks.peek()? {
		let lit = lit.to_string();
		toks.next();
		return Some(Box::new(InnerExpr::StringLit(lit)));
	}
	let Token::Ident(var) = toks.peek()? else { return None };
	if var == "let" {
		return parse_let(toks);
	}
	let var = Box::new(InnerExpr::Var(var.to_string()));
	toks.next();
	if toks.next_if_eq(&Token::OParen).is_none() {
		return Some(var);
	}
	let mut args = Vec::new();
	// '(' [ expr_or_type ( ',' expr_or_type )* ] ')'
	if toks.peek()? != &Token::CParen {
		let arg = parse_expr_or_type(toks)?;
		args.push(arg);
		while toks.peek()? != &Token::CParen {
			toks.next_if_eq(&Token::Comma)?;
			let arg = parse_expr_or_type(toks)?;
			args.push(arg);
		}
	}
	toks.next_if_eq(&Token::CParen)?;
	Some(Box::new(InnerExpr::Call(var, args)))
}

fn parse_function_type_param<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<FunctionTypeParam> {
	if *toks.peek()? == Token::Ident("Type".to_string()) {
		toks.next();
		toks.next_if_eq(&Token::Ident("as".to_string()))?;
		let Token::Ident(type_var) = toks.peek()? else { None? };
		let type_var = type_var.to_string();
		toks.next();
		return Some(FunctionTypeParam::TypeParam(type_var))
	}
	Some(FunctionTypeParam::Param(parse_type(toks)?))
}

fn parse_type<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<Type> {
	if toks.next_if_eq(&Token::Ident("Fn".to_string())).is_some() {
		toks.next_if_eq(&Token::OParen)?;
		let mut param_types = Vec::new();
		if toks.peek()? != &Token::CParen {
			let param_type = parse_function_type_param(toks)?;
			param_types.push(param_type);
			while toks.peek()? != &Token::CParen {
				toks.next_if_eq(&Token::Comma)?;
				let param_type = parse_function_type_param(toks)?;
				param_types.push(param_type);
			}
		}
		toks.next_if_eq(&Token::CParen)?;
		toks.next_if_eq(&Token::RArrow)?;
		let rettype = parse_type(toks)?;
		return Some(Box::new(InnerType::Function(param_types, rettype)))
	}
	let Token::Ident(type_var) = toks.peek()? else { None? };
	let type_var = type_var.to_string();
	toks.next();
	Some(Box::new(InnerType::TypeVar(type_var.to_string())))
}

fn parse_function<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<FunctionDefinition<Expr>> {
	toks.next_if_eq(&Token::Ident("fn".to_string()))?;
	let Token::Ident(name) = toks.peek()? else { return None };
	let name = name.to_string();
	toks.next();
	toks.next_if_eq(&Token::OParen)?;
	let mut params = Vec::new();
	if toks.peek()? != &Token::CParen {
		let Token::Ident(param_name) = toks.peek()? else { return None };
		let param_name = param_name.to_string();
		toks.next();
		toks.next_if_eq(&Token::Colon)?;
		let param_type = parse_type(toks)?;
		params.push((param_name, param_type));
		while toks.peek()? != &Token::CParen {
			toks.next_if_eq(&Token::Comma)?;
			let Token::Ident(param_name) = toks.peek()? else { return None };
			let param_name = param_name.to_string();
			toks.next();
			toks.next_if_eq(&Token::Colon)?;
			let param_type = parse_type(toks)?;
			params.push((param_name, param_type));
		}
	}
	toks.next_if_eq(&Token::CParen)?;
	toks.next_if_eq(&Token::RArrow)?;
	let rettype = parse_type(toks)?;
	toks.next_if_eq(&Token::OBrace)?;
	let body = parse_expr(toks)?;
	toks.next_if_eq(&Token::CBrace)?;
	Some(FunctionDefinition {
		name,
		function: Function {
			params,
			rettype,
			body
		}
	})
}

pub fn parse_program(tokens: Vec<Token>) -> Option<Program<Expr>> {
	let mut toks = tokens.into_iter().peekable();
	let mut functions = HashMap::new();
	while let Some(_) = toks.peek() {
		let fundef = parse_function(&mut toks)?;
		functions.insert(fundef.name, fundef.function);
	}
	Some(Program {
		functions
	})
}