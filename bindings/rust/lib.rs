//! This crate provides Fate (`.fate`) language support for the [tree-sitter][] parsing library.
//!
//! Typically, you will use the [`LANGUAGE`] constant to add this language to a
//! tree-sitter [`Parser`][], and then use the parser to parse some code:
//!
//! ```
//! let code = r#"
//! task greet
//!   take user, like profile
//!   like text
//!
//!   back 'Hello, {user.name}'
//! "#;
//! let mut parser = tree_sitter::Parser::new();
//! let language = tree_sitter_fate::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading Fate parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [`Parser`]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_fate() -> *const ();
}

/// The tree-sitter [`LanguageFn`] for Fate (`.fate`).
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_fate) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

/// The syntax highlighting query for Fate (`.fate`).
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

/// The indentation query for Fate (`.fate`).
pub const INDENTS_QUERY: &str = include_str!("../../queries/indents.scm");

/// The locals query for Fate (`.fate`).
pub const LOCALS_QUERY: &str = include_str!("../../queries/locals.scm");

/// The folding query for Fate (`.fate`).
pub const FOLDS_QUERY: &str = include_str!("../../queries/folds.scm");

/// The language injection query for Fate (`.fate`).
pub const INJECTIONS_QUERY: &str = include_str!("../../queries/injections.scm");

/// The symbol tags query for Fate (`.fate`).
pub const TAGS_QUERY: &str = include_str!("../../queries/tags.scm");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&LANGUAGE.into())
            .expect("Error loading Fate parser");
    }

    #[test]
    fn test_parses_modern_fate_constructs() {
        let source = r#"
load @fate/base/list
  find length
bear ./sub

sandbox network
  allow host, 'api.example.com'

mold invalid-port, like defect
  bind note, 'port must be between 1 and 65535'
  bind mark, 400
  link port, like number

band numeric
  mark shared

suit coach
  wear scorer
    task score
      take self
      like number

      back self.years

lace gzip-archive, mark bytes
  take archive, like gzip-file

  u8 0x1f
  u8 0x8b
  u32-le archive.modified-time
  bytes archive.compressed-data

task demo
  take user, like profile
  like text

  lead is-present(user.name)
  land is-present(back)

  firm n, grid.cells.length
  firm cell, matrix.0.1
  firm entry, table.{key}
  firm chained, a.b(x).c(y)
  firm maybe-name, user.name?
  firm stmt, make statement.dock
  firm sq, $x^2 + 1$
  firm q, query(select * from users where id = {{user-id}})
  firm p, pattern([0-9]{2,4})
  firm g, glob(**/*.(ts|js))
  firm s, schedule(0 9 * * 1-5)
  flex items, make list

  items.push(user.name)

  firm prose
    text
      Hello {user.name}
      Line two

  firm backup, wait tool
    command
      pg_dump
      --host localhost
      --port {port}
    bind timeout, 120s

  risk
    wait fs.read-file(./data/config.json)
    hook halt
      take problem
      halt invalid-port
        bind port, 0
    hook end
      cleanup()

  fork
    case is-above(n, 0)
      back 'ok: {user.name}'
    miss
      halt invalid-port
        bind port, n

dock /api/todos/:id
  task get
    back json-response(200)

rule even-sum-has-half
  take a, like integer
  take b, like integer
  lead even-a
    have k, like integer
      math a = 2 * k
  hold
    have n, like integer
      math a + b = 2 * n
  show
    draw even-a
      take k
      take proof-a
    find math k + k
    ring

test 'demo passes'
  want is-same(add(1, 2), 3)
"#;
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&LANGUAGE.into())
            .expect("Error loading Fate parser");
        let tree = parser.parse(source, None).expect("parse returned None");
        assert!(
            !tree.root_node().has_error(),
            "unexpected parse error: {}",
            tree.root_node().to_sexp()
        );
    }

    #[test]
    fn test_all_queries_compile() {
        let language: tree_sitter::Language = LANGUAGE.into();
        for (name, query_src) in [
            ("highlights", HIGHLIGHTS_QUERY),
            ("indents", INDENTS_QUERY),
            ("locals", LOCALS_QUERY),
            ("folds", FOLDS_QUERY),
            ("injections", INJECTIONS_QUERY),
            ("tags", TAGS_QUERY),
        ] {
            tree_sitter::Query::new(&language, query_src)
                .unwrap_or_else(|err| panic!("query `{name}` failed to compile: {err}"));
        }
    }
}
