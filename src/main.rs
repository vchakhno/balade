#![allow(dead_code)]
use std::{collections::HashMap, env, fs, iter::Peekable, str::Chars};

use itertools::Itertools;

#[derive(Debug, PartialEq, Eq)]
enum Token {
	Ident(String),
	StringLit(String),
	OParen,
	CParen,
	OBrace,
	CBrace,
	RArrow,
	Comma,
	Colon,
	Error
}

fn parse_string_lit(chars: &mut Peekable<Chars<'_>>) -> Option<String> {
	chars.next_if_eq(&'"')?;
	let lit = chars.peeking_take_while(|&c| c != '"').collect();
	chars.next_if_eq(&'"')?;
	Some(lit)
}

fn parse_ident(chars: &mut Peekable<Chars<'_>>) -> String {
	chars.peeking_take_while(|c| c.is_alphabetic()).collect()
}

fn tokenize(source: &str) -> Vec<Token> {
	let mut chars = source.chars().peekable();
	let mut tokens = Vec::new();
	while let Some(c) = chars.peek() {
		if c.is_whitespace() {
			chars.next();
			continue;
		}
		let tok = match c {
			'(' => {chars.next(); Token::OParen},
			')' => {chars.next(); Token::CParen},
			'{' => {chars.next(); Token::OBrace},
			'}' => {chars.next(); Token::CBrace},
			',' => {chars.next(); Token::Comma},
			':' => {chars.next(); Token::Colon},
			'-' => {
				chars.next();
				if let Some('>') = chars.peek() {
					chars.next();
					Token::RArrow
				} else {
					Token::Error
				}
			},
			_ => {
				if let Some(lit) = parse_string_lit(&mut chars) {
					Token::StringLit(lit)
				} else {
					let ident = parse_ident(&mut chars);
					if ident.is_empty() {
						chars.next();
						Token::Error
					} else {
						Token::Ident(ident)
					}
				}
			}

		};
		tokens.push(tok);
	}
	tokens
}

#[derive(Debug, PartialEq, Eq)]
enum InnerExpr {
	Var(String),
	StringLit(String),
	Call(Expr, Vec<Expr>)
}

type Expr = Box<InnerExpr>;

#[derive(Debug, PartialEq, Eq, Clone)]
enum InnerType {
	String,
	Stream,
	Function(Vec<Type>, Type)
}

type Type = Box<InnerType>;

#[derive(Debug, PartialEq, Eq, Clone)]
struct Function<Expr> {
	params: Vec<(String, Type)>,
	rettype: Type,
	body: Expr
}

#[derive(Debug, PartialEq, Eq, Clone)]
struct FunctionDefinition<Expr> {
	name: String,
	function: Function<Expr>
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Scope {
	Global,
	Local
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum InnerBoundExpr {
	Var(String, Scope),
	StringLit(String),
	Call(BoundExpr, Vec<BoundExpr>)
}

type BoundExpr = Box<InnerBoundExpr>;

struct Program<Expr> {
	functions: HashMap<String, Function<Expr>>
}

fn parse_expr<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<Expr> {
	if let Token::StringLit(lit) = toks.peek()? {
		let lit = lit.to_string();
		toks.next();
		return Some(Box::new(InnerExpr::StringLit(lit)));
	}
	let Token::Ident(var) = toks.peek()? else { return None };
	let var = Box::new(InnerExpr::Var(var.to_string()));
	toks.next();
	if toks.next_if_eq(&Token::OParen).is_none() {
		return Some(var);
	}
	let mut args = Vec::new();
	// '(' [ expr ( ',' expr )* ] ')'
	if toks.peek()? != &Token::CParen {
		let arg = parse_expr(toks)?;
		args.push(arg);
		while toks.peek()? != &Token::CParen {
			toks.next_if_eq(&Token::Comma)?;
			let arg = parse_expr(toks)?;
			args.push(arg);
		}
	}
	toks.next_if_eq(&Token::CParen)?;
	Some(Box::new(InnerExpr::Call(var, args)))
}

fn parse_type<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<Type> {
	if toks.next_if_eq(&Token::Ident("Stream".to_string())).is_some() {
		return Some(Box::new(InnerType::Stream))
	}
	if toks.next_if_eq(&Token::Ident("String".to_string())).is_some() {
		return Some(Box::new(InnerType::String))
	}
	if toks.next_if_eq(&Token::Ident("Fn".to_string())).is_some() {
		toks.next_if_eq(&Token::OParen)?;
		let mut param_types = Vec::new();
		if toks.peek()? != &Token::CParen {
			let param_type = parse_type(toks)?;
			param_types.push(param_type);
			while toks.peek()? != &Token::CParen {
				toks.next_if_eq(&Token::Comma)?;
				let param_type = parse_type(toks)?;
				param_types.push(param_type);
			}
		}
		toks.next_if_eq(&Token::CParen)?;
		toks.next_if_eq(&Token::RArrow)?;
		let rettype = parse_type(toks)?;
		return Some(Box::new(InnerType::Function(param_types, rettype)))
	}
	None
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

fn parse_program(tokens: Vec<Token>) -> Option<Program<Expr>> {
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
	}
}

fn resolve_names(program: Program<Expr>) -> Result<Program<BoundExpr>, String> {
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
	}
}

fn check_types(program: &Program<BoundExpr>) -> Result<(), String> {
	let globals = &program.functions;
	for fundef in program.functions.values() {
		let locals = fundef.params.iter().map(|param| param.clone()).collect();
		check_expr_type(&fundef.body, &globals, &locals, &fundef.rettype)?;
	}
	Ok(())
}

#[derive(Debug, PartialEq, Eq, Clone)]
enum Value {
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
				if args.len() < 1 {
					return Err("error: not enough arguments".to_string())
				}
				if args.len() > 1 {
					return Err("error: too many arguments".to_string())
				}
				let arg_value = execute_expr(&args[0], globals, locals)?;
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
	}
}

fn execute_program(program: Program<BoundExpr>) -> Result<(), String> {
	let Some(main) = program.functions.get("main") else {
		return Err("error: missing main function".to_string())
	};
	if main.params.is_empty() {
		return Err("error: main not enough parameters, found 0, expected 1".to_string())
	}
	if main.params.len() > 1 {
		let nb_params = main.params.len();
		return Err(format!("error: main too many parameters, found {nb_params}, expected 1"))
	}
	if &*main.params[0].1 != &InnerType::Function(vec![Box::new(InnerType::String)], Box::new(InnerType::Stream)) || *main.rettype != InnerType::Stream {
		return Err("error: main has a non-conformant signature".to_string())
	}

	let globals = &program.functions;
	let mut locals = HashMap::new();
	locals.insert(
		main.params[0].0.clone(),
		Value::BuiltinWrite
	);
	execute_expr(&main.body, globals, &locals)?;
	Ok(())
}

fn main() -> Result<(), String> {
	let file_path = env::args().nth(1).ok_or("error: missing source path argument")?;
	let contents = fs::read_to_string(file_path).map_err(|e| format!("error: bad path: {e}"))?;
	let tokens = tokenize(&contents);
	let program = parse_program(tokens).ok_or("error: invalid syntax")?;
	let bound_program = resolve_names(program)?;
	check_types(&bound_program)?;
	execute_program(bound_program)?;
	Ok(())
}
