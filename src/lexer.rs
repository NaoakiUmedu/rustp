#[derive(PartialEq, Eq, Debug)]
pub enum Token {
    // 整数(符号付き64bit整数)
    Integer(i64),
    // シンボル(整数または括弧以外の任意の文字のグループ)
    Symbol(String),
    // 左括弧
    LParen,
    // 右括弧
    RParen,
    // キーワード
    Keyword(String),
    // 演算子
    BinaryOp(String),
}

pub fn tokenize(program: &str) -> Option<Vec<Token>> {
    let spaced_program = program.replace("(", "( ").replace(")", " )");
    let words = spaced_program.split_whitespace();

    let mut tokens: Vec<Token> = Vec::new();

    for word in words {
        tokens.push(judge_token(word));
    }

    Some(tokens)
}

fn judge_token(word: &str) -> Token {
    match word {
        "(" => Token::LParen,
        ")" => Token::RParen,
        _ => {
            let i = word.parse::<i64>();
            if i.is_ok() {
                Token::Integer(i.unwrap())
            } else {
                if is_keyword(word) {
                    Token::Keyword(word.to_string())
                } else if is_binary_op(word) {
                    Token::BinaryOp(word.to_string())
                } else {
                    Token::Symbol(word.to_string())
                }
            }
        }
    }
}

fn is_keyword(word: &str) -> bool {
    let keywords = [
        "define", "list", "print", "lambda", "range", "cons", "car", "cdr", "length", "null?",
        "begin", "let", "if", "else", "cond",
    ];
    keywords.contains(&word)
}

fn is_binary_op(word: &str) -> bool {
    let binary_ops = ["+", "-", "*", "/", "%", "<", ">", "=", "!=", "|", "&"];
    binary_ops.contains(&word)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_lexer() {
        let tokens = tokenize("(+ 1 2)").unwrap_or(vec![]);
        assert_eq!(
            tokens,
            vec![
                Token::LParen,
                Token::BinaryOp("+".to_string()),
                Token::Integer(1),
                Token::Integer(2),
                Token::RParen,
            ]
        )
    }

    #[test]
    fn test_area_of_circle() {
        let program = "
            (
                (define r 10)
                (define pi 314)
                (* pi (* r r))
            )
        ";

        let tokens = tokenize(program).unwrap_or(vec![]);
        assert_eq!(
            tokens,
            vec![
                Token::LParen,
                Token::LParen,
                Token::Keyword("define".to_string()),
                Token::Symbol("r".to_string()),
                Token::Integer(10),
                Token::RParen,
                Token::LParen,
                Token::Keyword("define".to_string()),
                Token::Symbol("pi".to_string()),
                Token::Integer(314),
                Token::RParen,
                Token::LParen,
                Token::BinaryOp("*".to_string()),
                Token::Symbol("pi".to_string()),
                Token::LParen,
                Token::BinaryOp("*".to_string()),
                Token::Symbol("r".to_string()),
                Token::Symbol("r".to_string()),
                Token::RParen,
                Token::RParen,
                Token::RParen,
            ]
        );
    }
}
