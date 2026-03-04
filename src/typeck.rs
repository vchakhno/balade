use super::{BoundProgram, BoundFunction, BoundExpr, BoundFunType, BoundType, BoundParam, BoundFunTypeParam, InnerBoundType};

// `Context` encodes all variables in context and their type.
// The context is mutated when new variables are introduced or go out of scope.
pub struct Context(Vec<(String, BoundType)>);

fn get_fun_type(function: &BoundFunction) -> BoundFunType {
	let param_types: Vec<_> = function.params.iter().map(|param| {
		use BoundParam::*;
		match param {
			Param(_, ptype) => BoundFunTypeParam::Param(ptype.clone()),
			TypeParam(name) => BoundFunTypeParam::TypeParam(name.clone()),
		}
	}).collect();
	BoundFunType {
		param_types,
		return_type: function.rettype.clone()
	}
}

#[allow(unused_variables)]
pub fn check_expr_type(context: &mut Context, expr: &BoundExpr, expected_type: &BoundType) -> Result<(), String> {
	Ok(())
}

// `check_types` checks that every function application has arguments that match the parameter types.
pub fn check_types(program: &BoundProgram) -> Result<(), String> {
	let mut context = Context(
		program.functions.iter().map(|(name, fundef)| (
			name.clone(),
			Box::new(InnerBoundType::Function(get_fun_type(fundef)))
		)).collect()
	);
	for fundef in program.functions.values() {
		// We introduce the parameters in the context:
		let mut bindings_pushed = 0;
		for param in fundef.params.iter() {
			use BoundParam::*;
			let binding = match param {
				Param(name, ptype) => (name.clone(), ptype.clone()),
				TypeParam(name) => (name.clone(), Box::new(InnerBoundType::TypeName("Type".to_string())))
			};
			context.0.push(binding);
			bindings_pushed += 1;
		}

		// For now we only need to check the body, until we introduce functions returning types
		// ie. type constructors and dependent types
		check_expr_type(&mut context, &fundef.body, &fundef.rettype)?;

		context.0.drain((context.0.len() - bindings_pushed)..);
	}
	Ok(())
}
