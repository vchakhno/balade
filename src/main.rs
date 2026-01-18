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
	Call(Vec<Box<InnerExpr>>)
}

type Expr = Box<InnerExpr>;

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
	// Single argument for now
	let arg = parse_expr(toks)?;
	toks.next_if_eq(&Token::CParen)?;
	Some(Box::new(InnerExpr::Call(vec![var, arg])))
}

fn parse_program(tokens: Vec<Token>) -> Option<Expr> {
	let mut toks = tokens.into_iter().peekable();
	for header_tok in tokenize("fn main() -> Stream(Byte) {") {
		toks.next_if_eq(&header_tok)?;
	}
	let body = parse_expr(&mut toks)?;
	for footer_tok in tokenize("}") {
		toks.next_if_eq(&footer_tok)?;
	}
	Some(body)
}

fn main() -> Result<(), String> {
	let file_path = env::args().nth(1).expect("error: missing source path argument");
	let contents = fs::read_to_string(file_path).map_err(|e| format!("error: bad path: {e}"))?;
	let tokens = tokenize(&contents);
	let program = parse_program(tokens).ok_or("error: invalid syntax")?;
	print!("{program:?}");
	Ok(())
}
