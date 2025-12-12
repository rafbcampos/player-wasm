//! Expression lexer using logos

use logos::Logos;

/// Token types for the expression lexer
#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\n\r\f]+")]
pub enum Token {
    // Expression delimiters
    /// Start of expression `@[`
    #[token("@[")]
    ExprStart,
    /// End of expression `]@`
    #[token("]@")]
    ExprEnd,

    // Binding delimiters
    /// Start of binding `{{`
    #[token("{{")]
    BindingStart,
    /// End of binding `}}`
    #[token("}}")]
    BindingEnd,

    // Backtick for expression in binding
    /// Backtick for inline expressions
    #[token("`")]
    Backtick,

    // Literals
    /// Numeric literal (integer or float)
    #[regex(r"-?[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?", |lex| lex.slice().parse::<f64>().ok())]
    Number(f64),

    /// Double-quoted string literal
    #[regex(r#""([^"\\]|\\.)*""#, |lex| {
        let s = lex.slice();
        Some(unescape_string(&s[1..s.len()-1]))
    })]
    DoubleQuoteString(String),

    /// Single-quoted string literal
    #[regex(r#"'([^'\\]|\\.)*'"#, |lex| {
        let s = lex.slice();
        Some(unescape_string(&s[1..s.len()-1]))
    })]
    SingleQuoteString(String),

    // Keywords
    /// Boolean true
    #[token("true")]
    True,
    /// Boolean false
    #[token("false")]
    False,
    /// Null value
    #[token("null")]
    Null,
    /// Undefined value
    #[token("undefined")]
    Undefined,
    /// typeof operator
    #[token("typeof")]
    TypeOf,

    // Identifiers
    /// Identifier (variable or function name)
    #[regex(r"[a-zA-Z_$][a-zA-Z0-9_$]*", |lex| lex.slice().to_string())]
    Identifier(String),

    // Operators
    /// Addition operator `+`
    #[token("+")]
    Plus,
    /// Subtraction operator `-`
    #[token("-")]
    Minus,
    /// Multiplication operator `*`
    #[token("*")]
    Star,
    /// Division operator `/`
    #[token("/")]
    Slash,
    /// Modulo operator `%`
    #[token("%")]
    Percent,

    /// Strict equality `===`
    #[token("===")]
    StrictEq,
    /// Strict inequality `!==`
    #[token("!==")]
    StrictNotEq,
    /// Loose equality `==`
    #[token("==")]
    EqEq,
    /// Loose inequality `!=`
    #[token("!=")]
    NotEq,
    /// Less than or equal `<=`
    #[token("<=")]
    LtEq,
    /// Greater than or equal `>=`
    #[token(">=")]
    GtEq,
    /// Less than `<`
    #[token("<")]
    Lt,
    /// Greater than `>`
    #[token(">")]
    Gt,

    /// Logical AND `&&`
    #[token("&&")]
    And,
    /// Logical OR `||`
    #[token("||")]
    Or,
    /// Nullish coalescing `??`
    #[token("??")]
    NullishCoalesce,
    /// Logical NOT `!`
    #[token("!")]
    Not,

    /// Ternary question mark `?`
    #[token("?")]
    Question,
    /// Ternary/object colon `:`
    #[token(":")]
    Colon,

    /// Assignment `=`
    #[token("=")]
    Eq,

    // Punctuation
    /// Left parenthesis `(`
    #[token("(")]
    LParen,
    /// Right parenthesis `)`
    #[token(")")]
    RParen,
    /// Left bracket `[`
    #[token("[")]
    LBracket,
    /// Right bracket `]`
    #[token("]")]
    RBracket,
    /// Left brace `{`
    #[token("{")]
    LBrace,
    /// Right brace `}`
    #[token("}")]
    RBrace,
    /// Comma `,`
    #[token(",")]
    Comma,
    /// Dot `.`
    #[token(".")]
    Dot,
    /// Semicolon `;`
    #[token(";")]
    Semicolon,
}

impl Token {
    /// Get the string representation of a token
    pub fn as_str(&self) -> &'static str {
        match self {
            Token::ExprStart => "@[",
            Token::ExprEnd => "]@",
            Token::BindingStart => "{{",
            Token::BindingEnd => "}}",
            Token::Backtick => "`",
            Token::Number(_) => "<number>",
            Token::DoubleQuoteString(_) | Token::SingleQuoteString(_) => "<string>",
            Token::True => "true",
            Token::False => "false",
            Token::Null => "null",
            Token::Undefined => "undefined",
            Token::TypeOf => "typeof",
            Token::Identifier(_) => "<identifier>",
            Token::Plus => "+",
            Token::Minus => "-",
            Token::Star => "*",
            Token::Slash => "/",
            Token::Percent => "%",
            Token::StrictEq => "===",
            Token::StrictNotEq => "!==",
            Token::EqEq => "==",
            Token::NotEq => "!=",
            Token::LtEq => "<=",
            Token::GtEq => ">=",
            Token::Lt => "<",
            Token::Gt => ">",
            Token::And => "&&",
            Token::Or => "||",
            Token::NullishCoalesce => "??",
            Token::Not => "!",
            Token::Question => "?",
            Token::Colon => ":",
            Token::Eq => "=",
            Token::LParen => "(",
            Token::RParen => ")",
            Token::LBracket => "[",
            Token::RBracket => "]",
            Token::LBrace => "{",
            Token::RBrace => "}",
            Token::Comma => ",",
            Token::Dot => ".",
            Token::Semicolon => ";",
        }
    }

    /// Get string value if this is a string token
    pub fn as_string(&self) -> Option<&str> {
        match self {
            Token::DoubleQuoteString(s) | Token::SingleQuoteString(s) => Some(s),
            _ => None,
        }
    }
}

/// Unescape string literals
fn unescape_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => result.push('\n'),
                Some('r') => result.push('\r'),
                Some('t') => result.push('\t'),
                Some('\\') => result.push('\\'),
                Some('"') => result.push('"'),
                Some('\'') => result.push('\''),
                Some('0') => result.push('\0'),
                Some('u') => {
                    // Unicode escape: \uXXXX
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Ok(code) = u32::from_str_radix(&hex, 16)
                        && let Some(ch) = char::from_u32(code) {
                            result.push(ch);
                        }
                }
                Some(other) => {
                    result.push('\\');
                    result.push(other);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }

    result
}

/// Lexer wrapper with peek support
pub struct Lexer<'a> {
    inner: logos::Lexer<'a, Token>,
    peeked: Option<Option<Result<Token, ()>>>,
    source: &'a str,
}

impl<'a> Lexer<'a> {
    /// Create a new lexer
    pub fn new(source: &'a str) -> Self {
        Self {
            inner: Token::lexer(source),
            peeked: None,
            source,
        }
    }

    /// Peek at the next token without consuming it
    pub fn peek(&mut self) -> Option<&Result<Token, ()>> {
        if self.peeked.is_none() {
            self.peeked = Some(self.inner.next());
        }
        self.peeked.as_ref().unwrap().as_ref()
    }

    /// Get the current span
    pub fn span(&self) -> std::ops::Range<usize> {
        self.inner.span()
    }

    /// Get the current slice
    pub fn slice(&self) -> &'a str {
        self.inner.slice()
    }

    /// Get the source
    pub fn source(&self) -> &'a str {
        self.source
    }

    /// Get remaining source from current position
    pub fn remainder(&self) -> &'a str {
        self.inner.remainder()
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token, ()>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(peeked) = self.peeked.take() {
            peeked
        } else {
            self.inner.next()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lex_expression() {
        let mut lexer = Lexer::new("@[1 + 2]@");
        assert!(matches!(lexer.next(), Some(Ok(Token::ExprStart))));
        assert!(matches!(lexer.next(), Some(Ok(Token::Number(n))) if (n - 1.0).abs() < f64::EPSILON));
        assert!(matches!(lexer.next(), Some(Ok(Token::Plus))));
        assert!(matches!(lexer.next(), Some(Ok(Token::Number(n))) if (n - 2.0).abs() < f64::EPSILON));
        assert!(matches!(lexer.next(), Some(Ok(Token::ExprEnd))));
        assert!(lexer.next().is_none());
    }

    #[test]
    fn test_lex_binding() {
        let mut lexer = Lexer::new("{{foo.bar}}");
        assert!(matches!(lexer.next(), Some(Ok(Token::BindingStart))));
        assert!(matches!(lexer.next(), Some(Ok(Token::Identifier(s))) if s == "foo"));
        assert!(matches!(lexer.next(), Some(Ok(Token::Dot))));
        assert!(matches!(lexer.next(), Some(Ok(Token::Identifier(s))) if s == "bar"));
        assert!(matches!(lexer.next(), Some(Ok(Token::BindingEnd))));
    }

    #[test]
    fn test_lex_string() {
        let mut lexer = Lexer::new(r#""hello \"world\"""#);
        if let Some(Ok(Token::DoubleQuoteString(s))) = lexer.next() {
            assert_eq!(s, r#"hello "world""#);
        } else {
            panic!("Expected double quote string");
        }
    }

    #[test]
    fn test_lex_operators() {
        let input = "=== !== == != <= >= < > && || ?? !";
        let lexer = Lexer::new(input);
        let tokens: Vec<_> = lexer.filter_map(|t| t.ok()).collect();

        assert_eq!(tokens.len(), 12);
        assert_eq!(tokens[0], Token::StrictEq);
        assert_eq!(tokens[1], Token::StrictNotEq);
        assert_eq!(tokens[2], Token::EqEq);
        assert_eq!(tokens[3], Token::NotEq);
    }

    #[test]
    fn test_lex_function_call() {
        let mut lexer = Lexer::new("myFunc(arg1, arg2)");
        assert!(matches!(lexer.next(), Some(Ok(Token::Identifier(s))) if s == "myFunc"));
        assert!(matches!(lexer.next(), Some(Ok(Token::LParen))));
        assert!(matches!(lexer.next(), Some(Ok(Token::Identifier(s))) if s == "arg1"));
        assert!(matches!(lexer.next(), Some(Ok(Token::Comma))));
        assert!(matches!(lexer.next(), Some(Ok(Token::Identifier(s))) if s == "arg2"));
        assert!(matches!(lexer.next(), Some(Ok(Token::RParen))));
    }

    #[test]
    fn test_peek() {
        let mut lexer = Lexer::new("1 2 3");
        assert!(matches!(lexer.peek(), Some(Ok(Token::Number(n))) if (*n - 1.0).abs() < f64::EPSILON));
        assert!(matches!(lexer.peek(), Some(Ok(Token::Number(n))) if (*n - 1.0).abs() < f64::EPSILON)); // Still 1
        assert!(matches!(lexer.next(), Some(Ok(Token::Number(n))) if (n - 1.0).abs() < f64::EPSILON));
        assert!(matches!(lexer.peek(), Some(Ok(Token::Number(n))) if (*n - 2.0).abs() < f64::EPSILON));
    }
}
