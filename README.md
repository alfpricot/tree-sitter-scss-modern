# tree-sitter-scss-modern

[![Verify](https://github.com/alfpricot/tree-sitter-scss-modern/actions/workflows/verify.yml/badge.svg?branch=dev)](https://github.com/alfpricot/tree-sitter-scss-modern/actions/workflows/verify.yml)
[![crates.io](https://img.shields.io/crates/v/tree-sitter-scss-modern)](https://crates.io/crates/tree-sitter-scss-modern)
[![npm](https://img.shields.io/npm/v/tree-sitter-scss-modern)](https://www.npmjs.com/package/tree-sitter-scss-modern)
[![PyPI](https://img.shields.io/pypi/v/tree-sitter-scss-modern)](https://pypi.org/project/tree-sitter-scss-modern/)

A [tree-sitter](https://tree-sitter.github.io/tree-sitter/) grammar for current SCSS syntax.

This project is a maintained fork of [`tree-sitter-grammars/tree-sitter-scss`](https://github.com/tree-sitter-grammars/tree-sitter-scss), licensed under MIT. It adds the Sass module system (`@use` and `@forward` options), maps, variable flags, boolean operators, and other current syntax the original does not parse, keeping the original's node kinds.

## Installation

For Rust, add the crate next to `tree-sitter`:

```sh
cargo add tree-sitter tree-sitter-scss-modern
```

For Node.js, install the package next to `tree-sitter`:

```sh
npm install tree-sitter-scss-modern
```

A GitHub Packages copy is also published as `@alfpricot/tree-sitter-scss-modern`.

For Python (3.11 or later), install the package with its optional extra `core`, which pulls in `tree-sitter~=0.25`. The package is published to PyPI from the first release with PyPI publishing enabled; until then, install from a checkout with `pip install .`.

```sh
pip install "tree-sitter-scss-modern[core]"
```

For Go, add the module with `go get`. Go reads modules straight from the repository tags, so this works once a release tag contains `go.mod` (the next release after the Go binding was added):

```sh
go get github.com/alfpricot/tree-sitter-scss-modern@latest
```

### Requirements

- Rust 1.85 or later (`rust-version` in `Cargo.toml`) for the Rust binding.
- Node.js 24 or later for the Node.js binding. Releases ship prebuilt native addons for 64-bit Linux and Windows, so an npm install there needs no C toolchain. On any other platform, `node-gyp` builds the addon from source and needs a C compiler.
- Python 3.11 or later for the Python binding. Releases build abi3 wheels for 64-bit Linux and Windows; elsewhere, pip builds from the sdist and needs a C compiler.
- Go 1.26 or later and cgo (a C compiler) for the Go binding.

## Usage

Load the language into a parser from Rust:

```rust
let mut parser = tree_sitter::Parser::new();
let language = tree_sitter_scss_modern::LANGUAGE;
parser
    .set_language(&language.into())
    .expect("Error loading current SCSS syntax parser");
```

from Node.js:

```js
import Parser from 'tree-sitter';
import Language from 'tree-sitter-scss-modern';

const parser = new Parser();
parser.setLanguage(Language);
```

from Python:

```python
import tree_sitter_scss_modern as grammar
from tree_sitter import Language, Parser

parser = Parser(Language(grammar.language()))
tree = parser.parse(b"a { color: red; }")
```

or from Go:

```go
import (
	tree_sitter "github.com/tree-sitter/go-tree-sitter"
	tree_sitter_scss "github.com/alfpricot/tree-sitter-scss-modern/bindings/go"
)

parser := tree_sitter.NewParser()
defer parser.Close()
parser.SetLanguage(tree_sitter.NewLanguage(tree_sitter_scss.Language()))
```

The packages also ship `queries/highlights.scm` for syntax highlighting. The Rust crate, the Node.js package, and the Python module expose it as `HIGHLIGHTS_QUERY`. In Python it sits next to `language()`, which returns a capsule for `tree_sitter.Language`.

## CSS base grammar

The CSS rules come from `tree-sitter-css` 0.25.0. If you are upgrading from a release built on an older version, tree shapes have changed:

- `string_value` is no longer always a leaf. The text between the quotes appears as `string_content` children, and each backslash escape as an `escape_sequence` child. An empty string has no children.
- A `!` word other than `!important` in an unrecognized at-rule, such as `@foo !bar;`, is an `important_value`.

## How to contribute

Branch from `dev` and open the pull request against `dev`. Regenerate the committed parser after every `grammar.js` change and add a corpus test for it. [CONTRIBUTING.md](CONTRIBUTING.md) lists the build, test, and lint commands, and [ARCHITECTURE.md](ARCHITECTURE.md) describes how the pieces fit together.

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
