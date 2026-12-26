# tree-sitter-fate

Tree-sitter grammar for the [Fate](https://fate.surf) (`.fate`) programming language.

Supports indentation-scoped blocks via a zero-UB C99 external scanner (`src/scanner.c`), single-quoted text literals (`'...'`) with `{expr}` interpolation and backslash escapes, indented multiline `text`, `role text`, and `command` blocks, embedded language blocks (`role fate`, `role rust`, `role typescript`, `role sql`, `role css`, `role html`, `role markdown`, `role python`, `role shell`, `role lean`, `role glsl`, `role wgsl`, `role code(...)`) with injections, built-in grammar scopes (`math`, `query`, `pattern`, `glob`, `schedule`, `$...$`, inline `math ...`), dot member access (`grid.cells.length`, `user.name`, `matrix.0.1`, `table.{key}`, `a.b(x).c(y)`, `user.name?`, `make statement.bind`), slash paths for imports, routes, and globs (`/`, `./rel`, `../parent`, `@fate/base/list`, `/api/todos/:id`, `@/book/**/(code|view)/**/*.fate`, `**/*.fate`), bindings and control flow (`firm`, `flex`, `save`, `case`, `fork`, `sift`, `miss`, `walk`, `risk`, `back`, `halt`, `wait`), typed effects and capabilities (`mask`, `need`, `feed`, `host`), serialization (`lace`), bidirectional grammars (`mine`, `mint`), verification and proofs (`rule`, `fact`, `hold`, `lead`, `land`, `fall`, `show`, `want`, `test`), compile-time templates (`tree`, `fuse`), declarative views (`view`, `host`), stylesheets (`look`, `face`, `tone`, `knit`, `flow`), subprocesses (`tool`, `command`), package manifests and routes (`deck`, `bind`, `hook`, `work`, `sandbox`), and six query files (`highlights.scm`, `indents.scm`, `folds.scm`, `locals.scm`, `injections.scm`, `tags.scm`).

## Development

```sh
tree-sitter generate --no-bindings
tree-sitter test
cargo test
```

## Editor Setup

### Zed

Add the grammar to your Zed extension `extension.toml`:

```toml
[grammars.fate]
repository = "https://github.com/cluesurf/tree-sitter-fate"
rev = "make"
```

And declare `.fate` in `languages/fate/config.toml`:

```toml
name = "Fate"
grammar = "fate"
path_suffixes = ["fate"]
line_comments = ["# "]
```

### Neovim (`nvim-treesitter`)

Register the parser in your Neovim configuration:

```lua
local parser_config = require("nvim-treesitter.parsers").get_parser_configs()
parser_config.fate = {
  install_info = {
    url = "https://github.com/cluesurf/tree-sitter-fate",
    files = { "src/parser.c", "src/scanner.c" },
    branch = "make",
  },
  filetype = "fate",
}
vim.filetype.add({ extension = { fate = "fate" } })
```

Copy or symlink `queries/*.scm` into your Neovim `queries/fate/` runtime directory.

To highlight fenced ```` ```fate ```` blocks in Markdown, add the following to `after/queries/markdown/injections.scm`:

```scheme
(fenced_code_block
  (info_string
    (language) @_lang)
  (code_fence_content) @injection.content
  (#eq? @_lang "fate")
  (#set! injection.language "fate"))
```

### Helix

Add the language and grammar entries to `$XDG_CONFIG_HOME/helix/languages.toml` (your Helix config directory):

```toml
[[language]]
name = "fate"
scope = "source.fate"
injection-regex = "^fate$"
file-types = ["fate"]
comment-token = "#"
indent = { tab-width = 2, unit = "  " }
roots = ["deck.fate"]

[[grammar]]
name = "fate"
source = { git = "https://github.com/cluesurf/tree-sitter-fate", rev = "make" }
```

Then run `hx --grammar fetch && hx --grammar build`.

### GitHub Linguist

The grammar declares scope `source.fate` and file extension `.fate` in `tree-sitter.json` and `package.json`, with query paths for `highlights.scm`, `indents.scm`, `locals.scm`, `folds.scm`, `injections.scm`, and `tags.scm`.

## License

Apache-2.0
