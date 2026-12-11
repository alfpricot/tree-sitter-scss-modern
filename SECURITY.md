# Security policy

## Reporting a vulnerability

Do not open a public issue. Report it privately through [GitHub's private vulnerability reporting](https://github.com/alfpricot/tree-sitter-scss-modern/security/advisories/new), and include what you found, how to reproduce it, and the impact you expect.

## Scope

This policy covers the grammar, the external scanner, and the Rust, Node.js, Python, and Go bindings in this repository, as published: the `tree-sitter-scss-modern` crate on crates.io, the `tree-sitter-scss-modern` package on npm and its `@alfpricot/tree-sitter-scss-modern` copy on GitHub Packages, the Python package, the Go module, and the WebAssembly build attached to each GitHub Release. A memory-safety bug, a hang, or runaway memory use on untrusted input is in scope.

A defect in the tree-sitter runtime or CLI belongs to the [tree-sitter project](https://github.com/tree-sitter/tree-sitter); a defect that also exists in the upstream grammar belongs to [`tree-sitter-grammars/tree-sitter-scss`](https://github.com/tree-sitter-grammars/tree-sitter-scss).

## Supported versions

Only the latest release receives fixes. A fix ships as a new release cut from `main`.

## Practices

- Do not commit credentials, tokens, or keys; the `Verify` workflow scans the working tree and history for secrets.
- Keep the committed parser (`src/parser.c`) generated from `grammar.js` by the pinned `tree-sitter-cli` version; the `Verify` workflow fails on any difference.
- Dependabot opens weekly update pull requests against `dev`; review and merge them rather than letting dependencies age.
