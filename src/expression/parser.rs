//! Expression parser - recursive descent parser for Player expressions

// Allow missing docs on enum variant fields
#![allow(missing_docs)]

use super::ast::{BinaryOp, Expr, UnaryOp};
use super::lexer::{Lexer, Token};
use crate::error::{PlayerError, PlayerResult};
use crate::types::binding::{BindingPath, BindingSegment, QueryValue};

/// Expression parser
pub struct Parser<'a> {
    lexer: Lexer<'a>,
    source: &'a str,
}

impl<'a> Parser<'a> {
    /// Create a new parser
    pub fn new(source: &'a str) -> Self {
        Self {
            lexer: Lexer::new(source),
            source,
        }
    }

    /// Parse a full expression wrapped in @[...]@
    pub fn parse_expression(&mut self) -> PlayerResult<Expr> {
        self.expect(Token::ExprStart)?;
        let expr = self.parse_expr_body()?;
        self.expect(Token::ExprEnd)?;
        Ok(expr)
    }

    /// Parse an expression body (without @[...]@ delimiters)
    pub fn parse_expr_body(&mut self) -> PlayerResult<Expr> {
        self.parse_ternary()
    }

    /// Parse just a binding {{...}}
    pub fn parse_binding(&mut self) -> PlayerResult<BindingPath> {
        self.expect(Token::BindingStart)?;
        let path = self.parse_binding_path()?;
        self.expect(Token::BindingEnd)?;
        Ok(path)
    }

    /// Try to parse content - either an expression, binding, or raw string
    pub fn parse_content(source: &str) -> PlayerResult<ContentPart> {
        let trimmed = source.trim();

        // Check if it's an expression
        if trimmed.starts_with("@[") && trimmed.ends_with("]@") {
            let mut parser = Parser::new(trimmed);
            let expr = parser.parse_expression()?;
            return Ok(ContentPart::Expression(expr));
        }

        // Check if it's a binding
        if trimmed.starts_with("{{") && trimmed.ends_with("}}") {
            let mut parser = Parser::new(trimmed);
            let binding = parser.parse_binding()?;
            return Ok(ContentPart::Binding(binding));
        }

        // It's a literal string
        Ok(ContentPart::Literal(source.to_string()))
    }

    // Parsing methods by precedence (lowest to highest)

    fn parse_ternary(&mut self) -> PlayerResult<Expr> {
        let condition = self.parse_nullish_coalesce()?;

        if self.check(&Token::Question) {
            self.advance();
            let then_branch = self.parse_expr_body()?;
            self.expect(Token::Colon)?;
            let else_branch = self.parse_expr_body()?;

            Ok(Expr::Conditional {
                condition: Box::new(condition),
                then_branch: Box::new(then_branch),
                else_branch: Box::new(else_branch),
            })
        } else {
            Ok(condition)
        }
    }

    fn parse_nullish_coalesce(&mut self) -> PlayerResult<Expr> {
        let mut left = self.parse_or()?;

        while self.check(&Token::NullishCoalesce) {
            self.advance();
            let right = self.parse_or()?;
            left = Expr::Binary {
                op: BinaryOp::NullishCoalesce,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_or(&mut self) -> PlayerResult<Expr> {
        let mut left = self.parse_and()?;

        while self.check(&Token::Or) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                op: BinaryOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_and(&mut self) -> PlayerResult<Expr> {
        let mut left = self.parse_equality()?;

        while self.check(&Token::And) {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::Binary {
                op: BinaryOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_equality(&mut self) -> PlayerResult<Expr> {
        let mut left = self.parse_comparison()?;

        loop {
            let op = match self.peek_token() {
                Some(Token::StrictEq) => BinaryOp::StrictEq,
                Some(Token::StrictNotEq) => BinaryOp::StrictNotEq,
                Some(Token::EqEq) => BinaryOp::Eq,
                Some(Token::NotEq) => BinaryOp::NotEq,
                _ => break,
            };

            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> PlayerResult<Expr> {
        let mut left = self.parse_addition()?;

        loop {
            let op = match self.peek_token() {
                Some(Token::Lt) => BinaryOp::Lt,
                Some(Token::LtEq) => BinaryOp::LtEq,
                Some(Token::Gt) => BinaryOp::Gt,
                Some(Token::GtEq) => BinaryOp::GtEq,
                _ => break,
            };

            self.advance();
            let right = self.parse_addition()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_addition(&mut self) -> PlayerResult<Expr> {
        let mut left = self.parse_multiplication()?;

        loop {
            let op = match self.peek_token() {
                Some(Token::Plus) => BinaryOp::Add,
                Some(Token::Minus) => BinaryOp::Sub,
                _ => break,
            };

            self.advance();
            let right = self.parse_multiplication()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_multiplication(&mut self) -> PlayerResult<Expr> {
        let mut left = self.parse_unary()?;

        loop {
            let op = match self.peek_token() {
                Some(Token::Star) => BinaryOp::Mul,
                Some(Token::Slash) => BinaryOp::Div,
                Some(Token::Percent) => BinaryOp::Mod,
                _ => break,
            };

            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> PlayerResult<Expr> {
        let op = match self.peek_token() {
            Some(Token::Not) => Some(UnaryOp::Not),
            Some(Token::Minus) => Some(UnaryOp::Neg),
            Some(Token::TypeOf) => Some(UnaryOp::TypeOf),
            _ => None,
        };

        if let Some(op) = op {
            self.advance();
            let operand = self.parse_unary()?;
            Ok(Expr::Unary {
                op,
                operand: Box::new(operand),
            })
        } else {
            self.parse_postfix()
        }
    }

    fn parse_postfix(&mut self) -> PlayerResult<Expr> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.check(&Token::Dot) {
                self.advance();
                let property = self.expect_identifier()?;
                expr = Expr::Member {
                    object: Box::new(expr),
                    property,
                };
            } else if self.check(&Token::LBracket) {
                self.advance();
                let index = self.parse_expr_body()?;
                self.expect(Token::RBracket)?;
                expr = Expr::Index {
                    object: Box::new(expr),
                    index: Box::new(index),
                };
            } else if self.check(&Token::LParen) {
                // This handles the case where we have an expression like `obj.method()`
                // The identifier was already parsed, so we need to convert it
                if let Expr::Member { object, property } = expr {
                    self.advance();
                    let args = self.parse_arg_list()?;
                    self.expect(Token::RParen)?;
                    // Reconstruct as method call on object
                    expr = Expr::Call {
                        name: property,
                        args: std::iter::once(*object).chain(args).collect(),
                    };
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> PlayerResult<Expr> {
        let token = self.peek_token();

        match token {
            Some(Token::Null) | Some(Token::Undefined) => {
                self.advance();
                Ok(Expr::Null)
            }
            Some(Token::True) => {
                self.advance();
                Ok(Expr::Bool(true))
            }
            Some(Token::False) => {
                self.advance();
                Ok(Expr::Bool(false))
            }
            Some(Token::Number(n)) => {
                self.advance();
                Ok(Expr::Number(n))
            }
            Some(Token::DoubleQuoteString(s)) | Some(Token::SingleQuoteString(s)) => {
                self.advance();
                Ok(Expr::String(s))
            }
            Some(Token::BindingStart) => {
                let binding = self.parse_binding()?;

                // Check for assignment
                if self.check(&Token::Eq) {
                    self.advance();
                    let value = self.parse_expr_body()?;
                    Ok(Expr::Assignment {
                        binding,
                        value: Box::new(value),
                    })
                } else {
                    Ok(Expr::Binding(binding))
                }
            }
            Some(Token::Identifier(name)) => {
                self.advance();

                // Check if it's a function call
                if self.check(&Token::LParen) {
                    self.advance();
                    let args = self.parse_arg_list()?;
                    self.expect(Token::RParen)?;
                    Ok(Expr::Call { name, args })
                } else {
                    // Treat as binding (bare identifier)
                    Ok(Expr::Binding(BindingPath::from_segments(vec![
                        BindingSegment::Property(name),
                    ])))
                }
            }
            Some(Token::LParen) => {
                self.advance();
                let expr = self.parse_expr_body()?;
                self.expect(Token::RParen)?;
                Ok(expr)
            }
            Some(Token::LBracket) => {
                // Array literal
                self.advance();
                let mut items = Vec::new();

                if !self.check(&Token::RBracket) {
                    items.push(self.parse_expr_body()?);

                    while self.check(&Token::Comma) {
                        self.advance();
                        if self.check(&Token::RBracket) {
                            break; // trailing comma
                        }
                        items.push(self.parse_expr_body()?);
                    }
                }

                self.expect(Token::RBracket)?;
                Ok(Expr::Array(items))
            }
            Some(Token::LBrace) => {
                // Object literal
                self.advance();
                let mut entries = Vec::new();

                if !self.check(&Token::RBrace) {
                    entries.push(self.parse_object_entry()?);

                    while self.check(&Token::Comma) {
                        self.advance();
                        if self.check(&Token::RBrace) {
                            break; // trailing comma
                        }
                        entries.push(self.parse_object_entry()?);
                    }
                }

                self.expect(Token::RBrace)?;
                Ok(Expr::Object(entries))
            }
            _ => Err(self.unexpected_token("expression")),
        }
    }

    fn parse_object_entry(&mut self) -> PlayerResult<(String, Expr)> {
        let key = match self.peek_token() {
            Some(Token::Identifier(s)) => {
                self.advance();
                s
            }
            Some(Token::DoubleQuoteString(s)) | Some(Token::SingleQuoteString(s)) => {
                self.advance();
                s
            }
            _ => return Err(self.unexpected_token("object key")),
        };

        self.expect(Token::Colon)?;
        let value = self.parse_expr_body()?;

        Ok((key, value))
    }

    fn parse_arg_list(&mut self) -> PlayerResult<Vec<Expr>> {
        let mut args = Vec::new();

        if !self.check(&Token::RParen) {
            args.push(self.parse_expr_body()?);

            while self.check(&Token::Comma) {
                self.advance();
                args.push(self.parse_expr_body()?);
            }
        }

        Ok(args)
    }

    fn parse_binding_path(&mut self) -> PlayerResult<BindingPath> {
        let mut segments = Vec::new();

        // First segment
        segments.push(self.parse_binding_segment()?);

        // Additional segments
        loop {
            if self.check(&Token::Dot) {
                self.advance();
                segments.push(self.parse_binding_segment()?);
            } else if self.check(&Token::LBracket) {
                self.advance();
                segments.push(self.parse_bracket_segment()?);
                self.expect(Token::RBracket)?;
            } else {
                break;
            }
        }

        Ok(BindingPath::from_segments(segments))
    }

    fn parse_binding_segment(&mut self) -> PlayerResult<BindingSegment> {
        match self.peek_token() {
            Some(Token::Identifier(name)) => {
                self.advance();
                Ok(BindingSegment::Property(name))
            }
            Some(Token::Number(n)) => {
                self.advance();
                Ok(BindingSegment::Index(n as usize))
            }
            Some(Token::BindingStart) => {
                // Nested binding
                self.advance();
                let nested = self.parse_binding_path()?;
                self.expect(Token::BindingEnd)?;
                Ok(BindingSegment::Nested(nested.segments))
            }
            Some(Token::Backtick) => {
                // Expression segment
                self.advance();
                let expr = self.collect_until_backtick()?;
                Ok(BindingSegment::Expression(expr))
            }
            _ => Err(self.unexpected_token("binding segment")),
        }
    }

    fn parse_bracket_segment(&mut self) -> PlayerResult<BindingSegment> {
        match self.peek_token() {
            Some(Token::Number(n)) => {
                self.advance();
                Ok(BindingSegment::Index(n as usize))
            }
            Some(Token::Identifier(key)) => {
                self.advance();

                // Check for query syntax: key=value or key="value"
                if self.check(&Token::Eq) {
                    self.advance();
                    let value = self.parse_query_value()?;
                    Ok(BindingSegment::Query { key, value })
                } else {
                    Ok(BindingSegment::Property(key))
                }
            }
            Some(Token::DoubleQuoteString(s)) | Some(Token::SingleQuoteString(s)) => {
                self.advance();
                Ok(BindingSegment::Property(s))
            }
            Some(Token::BindingStart) => {
                self.advance();
                let nested = self.parse_binding_path()?;
                self.expect(Token::BindingEnd)?;
                Ok(BindingSegment::Nested(nested.segments))
            }
            _ => Err(self.unexpected_token("bracket content")),
        }
    }

    fn parse_query_value(&mut self) -> PlayerResult<QueryValue> {
        match self.peek_token() {
            Some(Token::DoubleQuoteString(s)) | Some(Token::SingleQuoteString(s)) => {
                self.advance();
                Ok(QueryValue::Literal(s))
            }
            Some(Token::Identifier(s)) => {
                self.advance();
                Ok(QueryValue::Literal(s))
            }
            Some(Token::Number(n)) => {
                self.advance();
                Ok(QueryValue::Literal(n.to_string()))
            }
            Some(Token::BindingStart) => {
                self.advance();
                let path = self.parse_binding_path()?;
                self.expect(Token::BindingEnd)?;
                Ok(QueryValue::Binding(path.segments))
            }
            _ => Err(self.unexpected_token("query value")),
        }
    }

    fn collect_until_backtick(&mut self) -> PlayerResult<String> {
        let mut result = String::new();
        let start = self.lexer.span().end;

        while let Some(token) = self.lexer.peek() {
            if matches!(token, Ok(Token::Backtick)) {
                self.advance();
                return Ok(result);
            }
            // Collect the slice
            result.push_str(self.lexer.slice());
            self.advance();
        }

        Err(PlayerError::ExpressionParseError {
            expression: self.source.to_string(),
            message: "Unterminated backtick expression".to_string(),
            position: Some(start),
        })
    }

    // Helper methods

    fn peek_token(&mut self) -> Option<Token> {
        self.lexer.peek().and_then(|r| r.clone().ok())
    }

    fn check(&mut self, expected: &Token) -> bool {
        self.peek_token()
            .is_some_and(|t| std::mem::discriminant(&t) == std::mem::discriminant(expected))
    }

    fn advance(&mut self) {
        self.lexer.next();
    }

    fn expect(&mut self, expected: Token) -> PlayerResult<()> {
        if self.check(&expected) {
            self.advance();
            Ok(())
        } else {
            Err(PlayerError::ExpressionParseError {
                expression: self.source.to_string(),
                message: format!("Expected '{}'", expected.as_str()),
                position: Some(self.lexer.span().start),
            })
        }
    }

    fn expect_identifier(&mut self) -> PlayerResult<String> {
        match self.peek_token() {
            Some(Token::Identifier(name)) => {
                self.advance();
                Ok(name)
            }
            _ => Err(self.unexpected_token("identifier")),
        }
    }

    fn unexpected_token(&self, expected: &str) -> PlayerError {
        PlayerError::ExpressionParseError {
            expression: self.source.to_string(),
            message: format!("Expected {}", expected),
            position: Some(self.lexer.span().start),
        }
    }
}

/// Parsed content part
#[derive(Debug, Clone)]
pub enum ContentPart {
    Literal(String),
    Binding(BindingPath),
    Expression(Expr),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_expression() {
        let mut parser = Parser::new("@[1 + 2]@");
        let expr = parser.parse_expression().unwrap();

        assert!(matches!(
            expr,
            Expr::Binary {
                op: BinaryOp::Add,
                ..
            }
        ));
    }

    #[test]
    fn test_parse_function_call() {
        let mut parser = Parser::new("@[myFunc(1, 2, 3)]@");
        let expr = parser.parse_expression().unwrap();

        if let Expr::Call { name, args } = expr {
            assert_eq!(name, "myFunc");
            assert_eq!(args.len(), 3);
        } else {
            panic!("Expected function call");
        }
    }

    #[test]
    fn test_parse_binding() {
        let mut parser = Parser::new("{{foo.bar.baz}}");
        let path = parser.parse_binding().unwrap();

        assert_eq!(path.segments.len(), 3);
    }

    #[test]
    fn test_parse_binding_in_expression() {
        let mut parser = Parser::new("@[{{foo}} + 1]@");
        let expr = parser.parse_expression().unwrap();

        assert!(matches!(
            expr,
            Expr::Binary {
                op: BinaryOp::Add,
                ..
            }
        ));
    }

    #[test]
    fn test_parse_ternary() {
        let mut parser = Parser::new("@[true ? 1 : 2]@");
        let expr = parser.parse_expression().unwrap();

        assert!(matches!(expr, Expr::Conditional { .. }));
    }

    #[test]
    fn test_parse_array_literal() {
        let mut parser = Parser::new("@[[1, 2, 3]]@");
        let expr = parser.parse_expression().unwrap();

        if let Expr::Array(items) = expr {
            assert_eq!(items.len(), 3);
        } else {
            panic!("Expected array");
        }
    }

    #[test]
    fn test_parse_object_literal() {
        let mut parser = Parser::new(r#"@[{"a": 1, "b": 2}]@"#);
        let expr = parser.parse_expression().unwrap();

        if let Expr::Object(entries) = expr {
            assert_eq!(entries.len(), 2);
        } else {
            panic!("Expected object");
        }
    }

    #[test]
    fn test_parse_comparison() {
        let mut parser = Parser::new("@[1 < 2 && 3 > 2]@");
        let expr = parser.parse_expression().unwrap();

        assert!(matches!(
            expr,
            Expr::Binary {
                op: BinaryOp::And,
                ..
            }
        ));
    }

    #[test]
    fn test_parse_assignment() {
        let mut parser = Parser::new("@[{{foo}} = 42]@");
        let expr = parser.parse_expression().unwrap();

        assert!(matches!(expr, Expr::Assignment { .. }));
    }

    #[test]
    fn test_operator_precedence() {
        let mut parser = Parser::new("@[1 + 2 * 3]@");
        let expr = parser.parse_expression().unwrap();

        // Should be 1 + (2 * 3), not (1 + 2) * 3
        if let Expr::Binary { op, left, right } = expr {
            assert_eq!(op, BinaryOp::Add);
            assert!(matches!(*left, Expr::Number(n) if (n - 1.0).abs() < f64::EPSILON));
            assert!(matches!(*right, Expr::Binary { op: BinaryOp::Mul, .. }));
        } else {
            panic!("Expected binary expression");
        }
    }
}
