//! This crate provides SCSS language support for the [tree-sitter][] parsing library.
//!
//! Typically, you will use the [LANGUAGE][] constant to add this language to a
//! tree-sitter [Parser][], and then use the parser to parse some code:
//!
//! ```
//! let code = "a { color: red; }";
//! let mut parser = tree_sitter::Parser::new();
//! let language = tree_sitter_scss_modern::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading SCSS parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [Parser]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

unsafe extern "C" {
    fn tree_sitter_scss() -> *const ();
}

/// The tree-sitter [`LanguageFn`][LanguageFn] for this grammar.
///
/// [LanguageFn]: https://docs.rs/tree-sitter-language/*/tree_sitter_language/struct.LanguageFn.html
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_scss) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading SCSS parser");
    }

    // These live here rather than in the corpus because `.gitattributes` normalizes the corpus
    // files to LF, which would silently rewrite a CRLF case.
    fn has_error(code: &str) -> bool {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading SCSS parser");
        parser.parse(code, None).unwrap().root_node().has_error()
    }

    #[test]
    fn test_string_line_continuations() {
        for line_break in ["\n", "\r\n", "\r", "\x0c"] {
            for quote in ['"', '\''] {
                // The `b:c` declaration also exercises the scanner's lookahead past the string.
                for code in [
                    format!("a {{ b: {quote}x\\{line_break}y{quote}; }}"),
                    format!("a {{ b:c {quote}x\\{line_break}{{y{quote}; }}"),
                    format!("a {{ b: {quote}\\41{line_break}y{quote}; }}"),
                ] {
                    assert!(!has_error(&code), "{code:?}");
                }
            }
        }
    }

    #[test]
    fn test_line_breaks_in_multiline_interpolation_and_name_escapes() {
        for line_break in ["\n", "\r\n"] {
            for code in [
                format!("a {{ b: \"x #{{{line_break}$c{line_break}}} y\"; }}"),
                format!("a {{ b: 'x #{{{line_break}$c{line_break}}} y'; }}"),
                format!(".\\31{line_break}a {{ b: c; }}"),
            ] {
                assert!(!has_error(&code), "{code:?}");
            }
        }
    }

    #[test]
    fn test_delimiters_after_backslashes_and_interpolation_lookahead() {
        for code in [
            "a { b: c\\\\; d: e; }",
            "a{b:c\\\\}",
            "a { b: c\\\\#{$d}; }",
            "a { b: url(c\\\\); }",
            "a { b: x/\\\n; }",
            "a { b: x#\\\n; }",
            "a {\n  b:c \"#{\";\n  d { e: f; }\n}",
            "a { b: \"#{map-get($m, // it's the key\n    k)}\"; }",
        ] {
            assert!(!has_error(code), "{code:?}");
        }
    }

    #[test]
    fn test_unescaped_line_break_in_string_is_an_error() {
        assert!(has_error("a { b: \"x\ny\"; }"));
        assert!(has_error("a { b: \"x\n\"; }"));
        assert!(has_error("a { b: \"x\r\n\"; }"));
        // The literal text around a multi-line interpolation still cannot break.
        assert!(has_error("a { b: \"x\n#{$c}\"; }"));
        assert!(has_error("a { b: \"#{\n$c} x\ny\"; }"));
        assert!(has_error("a { b: \"#{\n$c\"; }"));
    }
}
