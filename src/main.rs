#![allow(dead_code)]
use std::{env, fs, iter::Peekable, str::Chars};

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

#[derive(Debug, PartialEq, Eq)]
enum InnerType {
	String,
	Stream,
	Function(Type, Type)
}

type Type = Box<InnerType>;

struct Function {
	name: String,
	params: Vec<(String, Type)>,
	rettype: Type,
	body: Expr
}

struct Program {
	functions: Vec<Function>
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
	// for now, ignore function types
	if toks.next_if_eq(&Token::Ident("Stream".to_string())).is_some() {
		toks.next_if_eq(&Token::OParen)?;
		toks.next_if_eq(&Token::Ident("Byte".to_string()))?;
		toks.next_if_eq(&Token::CParen)?;
		Some(Box::new(InnerType::Stream))
	} else {
		toks.next_if_eq(&Token::Ident("String".to_string()))?;
		Some(Box::new(InnerType::String))
	}
}

fn parse_function<I: Iterator<Item = Token>>(toks: &mut Peekable<I>) -> Option<Function> {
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
		println!("Here");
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
	Some(Function {
		name,
		params,
		rettype,
		body
	})
}

fn parse_program(tokens: Vec<Token>) -> Option<Program> {
	let mut toks = tokens.into_iter().peekable();
	let mut functions = Vec::new();
	while let Some(_) = toks.peek() {
		let function = parse_function(&mut toks)?;
		functions.push(function);
	}
	Some(Program {
		functions
	})
}

fn execute_program(program: Program) -> Result<(), String> {
	let Some(main) = program.functions.iter().find(|func| func.name == "main") else {
		return Err("error: missing main function".to_string())
	};
	if !main.params.is_empty() || *main.rettype != InnerType::Stream {
		return Err("error: main has a non-conformant signature".to_string())
	}
	let expr = &*main.body;
	let InnerExpr::Call(callee, args) = expr else {
		return Err("error: invalid statement".to_string())
	};
	if **callee != InnerExpr::Var("write".to_string()) {
		return Err(format!("error: {callee:?}: unknown function"))
	}
	if args.is_empty() {
		return Err("error: not enough arguments".to_string())
	}
	if args.len() > 1 {
		return Err("error: too many arguments".to_string())
	}
	let InnerExpr::StringLit(ref message) = *args[0] else {
		return Err("error: wrong argument type (expected string)".to_string())
	};
	print!("{message}");
	Ok(())
}

fn main() -> Result<(), String> {
	let file_path = env::args().nth(1).ok_or("error: missing source path argument")?;
	let contents = fs::read_to_string(file_path).map_err(|e| format!("error: bad path: {e}"))?;
	let tokens = tokenize(&contents);
	let program = parse_program(tokens).ok_or("error: invalid syntax")?;
	execute_program(program)?;
	Ok(())
}
