#![allow(dead_code)]
use std::{iter::Peekable, str::Chars};

use itertools::Itertools;

#[derive(Debug, PartialEq, Eq)]
pub enum Token {
	Ident(String),
	StringLit(String),
	OParen,
	CParen,
	OBrace,
	CBrace,
	RArrow,
	Equal,
	Semicolon,
	Comma,
	Colon,
	Error
}

fn parse_string_lit(chars: &mut Peekable<Chars<'_>>) -> Option<String> {
	chars.next_if_eq(&'"')?;
	let mut lit = String::new();
	while *chars.peek()? != '"' {
		if *chars.peek()? != '\\' {
			lit.push(chars.next()?);
			continue;
		}
		// Support for \", \\, \n, \t
		chars.next();
		match *chars.peek()? {
			'"' => lit.push(chars.next()?),
			'\\' => lit.push(chars.next()?),
			'n' => {
				lit.push('\n');
				chars.next();
			},
			't' => {
				lit.push('\t');
				chars.next();
			},
			// Todo: error for bad escape sequence
			_ => None?
		}
	}
	chars.next();
	Some(lit)
}

fn parse_ident(chars: &mut Peekable<Chars<'_>>) -> String {
	chars.peeking_take_while(|c| c.is_alphabetic() || *c == '_' || *c == '-' ).collect()
}

pub fn tokenize(source: &str) -> Vec<Token> {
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
			'=' => {chars.next(); Token::Equal}
			';' => {chars.next(); Token::Semicolon}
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

