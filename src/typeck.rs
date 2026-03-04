use super::{BoundProgram, BoundFunction, BoundExpr, BoundFunType, BoundType, BoundParam, BoundFunTypeParam, InnerBoundType};

// `Context` encodes all variables in context and their type.
// The context is mutated when new variables are introduced or go out of scope.
#[derive(Debug, PartialEq, Eq, Clone)]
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

impl Context {
	pub fn new() -> Self {
		Context(Vec::new())
	}

	pub fn from(bindings: impl IntoIterator<Item=(String, BoundType)>) -> Self {
		Context(bindings.into_iter().collect())
	}

	// Helper to introduce a single variable in context and clean it up afterwards
	pub fn with_binding<T>(&mut self, name: String, btype: BoundType, block: impl FnOnce(&mut Context) -> T) -> T {
		self.0.push((name, btype));
		let ret = block(self);
		self.0.pop();
		ret
	}

	// Helper to introduce multiple variables in context and clean them up afterwards
	pub fn with_bindings<T>(&mut self, bindings: impl IntoIterator<Item=(String, BoundType)>, block: impl FnOnce(&mut Context) -> T) -> T {
		let mut bindings_pushed = 0;
		for binding in bindings.into_iter() {
			self.0.push(binding);
			bindings_pushed += 1;
		}
		let ret = block(self);
		self.0.drain((self.0.len() - bindings_pushed)..);
		ret
	}
}

#[allow(unused_variables)]
pub fn check_expr_type(context: &mut Context, expr: &BoundExpr, expected_type: &BoundType) -> Result<(), String> {
	println!("{context:#?}");
	println!("");
	Ok(())
}

// `check_types` checks that every function application has arguments that match the parameter types.
pub fn check_types(program: &BoundProgram) -> Result<(), String> {
	let mut context = Context::from(
		program.functions.iter().map(|(name, fundef)| (
			name.clone(),
			Box::new(InnerBoundType::Function(get_fun_type(fundef)))
		))
	);
	for fundef in program.functions.values() {
		// We introduce the parameters in the context:
		let params = fundef.params.iter().map(|param| {
			use BoundParam::*;
			match param {
				Param(name, ptype) => (name.clone(), ptype.clone()),
				TypeParam(name) => (name.clone(), Box::new(InnerBoundType::TypeName("Type".to_string())))
			}
		});
		context.with_bindings::<Result<(), String>>(params, |context: &mut Context| {
			// For now we only need to check the body, until we introduce functions returning types
			// ie. type constructors and dependent types
			check_expr_type(context, &fundef.body, &fundef.rettype)?;
			Ok(())
		})?;
	}
	Ok(())
}
