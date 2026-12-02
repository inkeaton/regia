//! The Regia 1.5 lexer.
//!
//! When the module is given the source text, it is converted into a set
//! of meaningful tokens. `layout` will then work on these tokens.

/// Token kinds.
#[derive(Debug, PartialEq)]
enum Kind {
    /// Whitespace characters, " " or "\t".
    /// Multiple nearby will be united into a single token.
    Whitespace,
    /// Newline, "\n" or "\r\n".
    LineBreak,
    /// An unknown token, or one whose recognition branch is not yet implemented.
    Error,
    /// UTF-8 `ByteOrderMark`, "\u{FEFF}", valid
    /// only at the beginning of the text.
    ByteOrderMark,
}

/// A Token, a meaningful component of the source text.
///
/// It contains its byte range and its kind.
#[derive(Debug, PartialEq)]
struct Token {
    /// The kind of token we're pointing to.
    kind: Kind,
    /// The position in bytes of the Token in the input source.
    range: std::ops::Range<usize>,
}

/// Walks the `text` source string and collects its tokens in a vector.
///
/// Every byte is contained in exactly one single token.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "only tests call `scan` until M2's `regia build`")
)]
fn scan(text: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut pos = 0;

    loop {
        let rest = &text[pos..];

        let (kind, length) = if rest.starts_with("\u{FEFF}") && pos == 0 {
            (Kind::ByteOrderMark, '\u{FEFF}'.len_utf8())
        } else if rest.starts_with("\r\n") {
            (Kind::LineBreak, 2)
        } else if rest.starts_with("\n") {
            (Kind::LineBreak, 1)
        } else if rest.starts_with([' ', '\t']) {
            let trimmed = rest.trim_start_matches([' ', '\t']);
            // `trimmed` is a suffix of `rest`, so it's never longer
            (Kind::Whitespace, rest.len() - trimmed.len())
        } else {
            match rest.chars().next() {
                Some(character) => (Kind::Error, character.len_utf8()),
                None => break,
            }
        };

        tokens.push(Token {
            kind,
            range: pos..pos + length,
        });

        pos += length;
    }

    tokens
}

// == Tests ====================================================================

#[cfg(test)]
#[allow(clippy::missing_panics_doc, reason = "a panic is how a test fails")]
mod tests {
    use super::*;

    /// A space between two stray characters is one whitespace token.
    #[test]
    fn space_is_whitespace() {
        let tokens = scan("a b");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::Error,
                    range: 0..1
                },
                Token {
                    kind: Kind::Whitespace,
                    range: 1..2
                },
                Token {
                    kind: Kind::Error,
                    range: 2..3
                },
            ]
        );
    }

    /// A `\r\n` token is one single linebreak.
    #[test]
    fn rn_is_one_linebreak() {
        let tokens = scan("a\r\nb");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::Error,
                    range: 0..1
                },
                Token {
                    kind: Kind::LineBreak,
                    range: 1..3
                },
                Token {
                    kind: Kind::Error,
                    range: 3..4
                },
            ]
        );
    }

    /// Using all three kinds of ranges together they are correctly identified.
    #[test]
    fn using_all_three_kinds_together() {
        let tokens = scan("a \r\n");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::Error,
                    range: 0..1
                },
                Token {
                    kind: Kind::Whitespace,
                    range: 1..2
                },
                Token {
                    kind: Kind::LineBreak,
                    range: 2..4
                },
            ]
        );
    }

    /// A `\u{FEFF}` token at the beginning is allowed.
    #[test]
    fn bom_at_the_start_is_ok() {
        let tokens = scan("\u{FEFF}a");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::ByteOrderMark,
                    range: 0..3
                },
                Token {
                    kind: Kind::Error,
                    range: 3..4
                },
            ]
        );
    }

    /// A `\u{FEFF}` token later on is an error.
    #[test]
    fn bom_not_at_the_start_is_an_error() {
        let tokens = scan("a\u{FEFF}");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::Error,
                    range: 0..1
                },
                Token {
                    kind: Kind::Error,
                    range: 1..4
                },
            ]
        );
    }

    /// A `\r` token alone is an error.
    #[test]
    fn alone_r_is_an_error() {
        let tokens = scan("a\rb");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::Error,
                    range: 0..1
                },
                Token {
                    kind: Kind::Error,
                    range: 1..2
                },
                Token {
                    kind: Kind::Error,
                    range: 2..3
                },
            ]
        );
    }

    /// Nearby whitespace characters are one token.
    #[test]
    fn multiple_whitespace_is_one_token() {
        let tokens = scan("  \t\n");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::Whitespace,
                    range: 0..3
                },
                Token {
                    kind: Kind::LineBreak,
                    range: 3..4
                },
            ]
        );
    }

    /// A `è` token occupies two bytes and is a single token.
    #[test]
    fn utf_is_a_single_token() {
        let tokens = scan("ab cè\n");
        assert_eq!(
            tokens,
            vec![
                Token {
                    kind: Kind::Error,
                    range: 0..1
                },
                Token {
                    kind: Kind::Error,
                    range: 1..2
                },
                Token {
                    kind: Kind::Whitespace,
                    range: 2..3
                },
                Token {
                    kind: Kind::Error,
                    range: 3..4
                },
                Token {
                    kind: Kind::Error,
                    range: 4..6
                },
                Token {
                    kind: Kind::LineBreak,
                    range: 6..7
                },
            ]
        );
    }

    /// Joining the input text over all tokens gives back the input.
    #[test]
    fn joined_tokens_are_the_input() {
        let text = "a b\r\nce f\n";
        let tokens = scan(text);
        let mut stitched: String = String::new();
        for tok in &tokens {
            stitched.push_str(&text[tok.range.clone()]);
        }
        assert_eq!(text, stitched);
    }
}
