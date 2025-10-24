use std::collections::HashMap;

use thiserror::Error;

use super::ast::{Binding, Op, Stmt, Type, Value};

#[derive(Default, Debug)]
pub struct SymbolTable {
    scopes: Vec<ScopedTable>,
    current_scope: usize,
    scope_count: usize,
}

#[derive(Default, Debug)]
struct ScopedTable {
    symbols: HashMap<String, TableRow>,
    scope: usize,
    parent: Option<usize>,
}

#[derive(Debug, Clone)]
pub(crate) struct TableRow {
    name: String,
    pub(crate) r#type: Type,
    val: Option<Value>,
}

impl SymbolTable {
    pub fn new() -> SymbolTable {
        SymbolTable {
            scopes: vec![ScopedTable::new(0, None)],
            current_scope: 0,
            scope_count: 0,
        }
    }

    fn enter_scope(&mut self) {
        self.scope_count += 1;
        self.scopes
            .push(ScopedTable::new(self.scope_count, Some(self.current_scope)));
        self.current_scope = self.scope_count;
    }

    fn exit_scope(&mut self) {
        if let Some(parent) = self.scopes[self.current_scope].parent {
            self.current_scope = parent;
        }
    }

    fn insert_or_update(&mut self, name: String, row: TableRow) {
        self.scopes[self.current_scope].symbols.insert(name, row);
    }

    pub(crate) fn get_binding(&self, name: &str) -> Option<&TableRow> {
        let mut idx = self.current_scope;
        loop {
            if let Some(row) = self.scopes[idx].symbols.get(name) {
                return Some(row);
            }
            match self.scopes[idx].parent {
                Some(parent) => idx = parent,
                None => return None,
            }
        }
    }

    fn assing_binding(&mut self, name: &str, value: Option<Value>) {
        let mut idx = self.current_scope;
        loop {
            if let Some(row) = self.scopes[idx].symbols.get_mut(name) {
                row.val = value;
                break;
            }
            match self.scopes[idx].parent {
                Some(parent) => idx = parent,
                None => unreachable!(),
            }
        }
    }
}

impl ScopedTable {
    fn new(scope: usize, parent: Option<usize>) -> ScopedTable {
        ScopedTable {
            scope,
            parent,
            ..Default::default()
        }
    }
}

#[derive(Error, Debug)]
pub enum SemanticError {
    #[error("undeclared variable {0}")]
    UndeclaredVariable(String),
    #[error("mismatch type, expected {0}, found {1}")]
    ExprMismatchType(Type, Type),
    #[error("missing type anotation for binding {0}")]
    MissingTypeAnotation(String),
    #[error("type {0} is incompatible for {1} operation")]
    IncompatibleType(Type, Op),
}

pub fn semantic(ast: &[Stmt], symbol_table: &mut SymbolTable) -> Result<(), Vec<SemanticError>> {
    let mut errors = Vec::new();

    for stmt in ast {
        match stmt {
            Stmt::Binding(binding) => match binding {
                Binding::Full { name, r#type, expr } => {
                    let r#type = match expr.expr_type(*r#type, symbol_table) {
                        Ok(Type::Unknown) => {
                            errors.push(SemanticError::MissingTypeAnotation(name.clone()));
                            continue;
                        }
                        Ok(expr_type) => expr_type,
                        Err(err) => {
                            errors.push(err);
                            continue;
                        }
                    };

                    symbol_table.insert_or_update(
                        name.clone(),
                        TableRow {
                            name: name.clone(),
                            r#type,
                            val: expr.const_eval(),
                        },
                    );
                }
                Binding::Semi { name, r#type } => {
                    symbol_table.insert_or_update(
                        name.clone(),
                        TableRow {
                            name: name.clone(),
                            r#type: *r#type,
                            val: None,
                        },
                    );
                }
            },
            Stmt::Assignment { name, rhs } => {
                let binding = match symbol_table.get_binding(name.as_ref()) {
                    Some(binding) => binding,
                    None => {
                        errors.push(SemanticError::UndeclaredVariable(name.clone()));
                        continue;
                    }
                };
                match rhs.expr_type(Some(binding.r#type), symbol_table) {
                    Ok(expr_type) => expr_type,
                    Err(err) => {
                        errors.push(err);
                        continue;
                    }
                };
                symbol_table.assing_binding(name.as_ref(), rhs.const_eval());
            }
            Stmt::If { condition, body } => {
                match condition.expr_type(Some(Type::Bool), symbol_table) {
                    Ok(Type::Bool) => {
                        symbol_table.enter_scope();
                        if let Err(body_errors) = semantic(body, symbol_table) {
                            errors.extend(body_errors);
                        }
                        symbol_table.exit_scope();
                    }
                    Ok(r#type) => errors.push(SemanticError::ExprMismatchType(Type::Bool, r#type)),
                    Err(err) => {
                        errors.push(err);
                        continue;
                    }
                };
            }
            Stmt::Print(_) => continue,
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(())
}
