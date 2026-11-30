# Releasing Bluebell

One GitHub release publishes three artifacts, all carrying the same version:

| Artifact | Registry | Built from | Workflow job |
|---|---|---|---|
| `bluebell-akn` (pure Python) | PyPI | repo root | `pypi-publish` |
| `bluebell-akn-rs` (optional Rust extension) | PyPI | `crates/bluebell-python` | `rust-wheels` / `rust-sdist` / `rust-pypi-publish` |
| `@lawsafrica/bluebell-wasm` (WebAssembly) | npm | `crates/bluebell-wasm` | `npm-publish` |

The Rust crates are deliberately **not** published to crates.io
(`bluebell-wasm` is marked `publish = false`; the others are simply never
published).

## Release steps

1. Bump the version in **both** places, keeping them identical:
   - `bluebell/__init__.py` — `__version__`
   - root `Cargo.toml` — `[workspace.package].version`
     (all Rust crates inherit it, and `cargo build` will refresh `Cargo.lock`)

2. Run the full verification set (`poe test` runs all three):

   ```sh
   cargo test
   python -m unittest discover -s tests -t .
   cd crates/bluebell-wasm && wasm-pack test --node && cd ../..
   ```

   If the release includes parser changes, also run the large-document parity
   test:

   ```sh
   cargo test -p bluebell-core --test python_xml_parity income_tax_xml_roundtrip_parse_matches_python -- --ignored --nocapture
   ```

3. Commit, push, and create a GitHub release (with a `vX.Y.Z` tag). Creating
   the release triggers `.github/workflows/publish.yml`, which runs all the
   publish jobs above.

4. Confirm the results:
   - https://pypi.org/p/bluebell-akn
   - https://pypi.org/p/bluebell-akn-rs
   - https://www.npmjs.com/package/@lawsafrica/bluebell-wasm

## Updating grammar consumers

A parser release alone does not update the browser editor. For a grammar or
XML-to-text change, check each consumer before considering the feature available:

| Consumer | What to update |
|---|---|
| `bluebell-akn` | Update the reference grammar/parser and regenerate the Python parser with `make`. Keep `bluebell/akn_text.xsl` in sync so the new markup also unparses. |
| `bluebell-akn-rs` and `@lawsafrica/bluebell-wasm` | Update the Rust grammar and XML construction to match Python exactly, with shared parity and WASM tests. Publish these with the same version as `bluebell-akn`, using the release workflow above. |
| [`@lawsafrica/bluebell-monaco`](https://github.com/laws-africa/bluebell-monaco) | Update the Monarch inline/keyword rules in `src/language.js`. Regenerate its bundled unparse stylesheet, `src/xslt.js`, using `./update-xslt-from-bluebell.sh /path/to/bluebell/bluebell/akn_text.xsl`; do not hand-edit the generated XSL. Test and release Monaco separately. |
| Applications such as Indigo | Update the Python and npm dependency pins/lockfiles for the artifacts they actually use, then rebuild browser assets. A server-side parser update does not replace a bundled WASM parser, Monaco grammar or unparse stylesheet. |

When a new AKN element also needs display or editing behavior, update the shared
HTML/PDF renderers and editor conversion/preservation in Indigo, and the HTML
styles in Law Widgets as needed. Those are separate packages and releases;
parsing support does not provide rendering or editor round trips automatically.

Bluebell's [Monaco update workflow](.github/workflows/update-bluebell-monaco.yml)
runs after `bluebell/akn_text.xsl` changes reach `main`. It dispatches Monaco's
XSL update workflow, which generates a separate stylesheet-update PR. Confirm
that PR was created, tested and merged before releasing Monaco. This automation
only synchronizes the unparse stylesheet: **Monaco grammar/tokenizer changes
must be made explicitly**. Changes on a feature branch have not reached this
automation; regenerate against that checkout when testing coordinated PRs.

For example, adding `fillin` requires Python/Rust/WASM parse parity, the generic
inline unparse mapping, Monaco's lowercase inline keyword and refreshed bundled
XSL, then renderer/editor support and application dependency updates. Include
at least one example in `tests/roundtrip/`; its text fixtures are also discovered
by the Rust/Python parity suite. Run the required suites in each changed package
and verify a document round trip in the consuming editor.

## What the workflow publishes

- **`bluebell-akn`**: sdist + pure wheel via `python -m build`, uploaded with PyPI trusted publishing (GitHub
  environment `pypi`).
- **`bluebell-akn-rs`**: abi3 wheels for Linux (x86_64, aarch64 manylinux), macOS (universal2), and Windows (x64), built
  with maturin. abi3 means one wheel per platform covers CPython 3.12+, so new Python versions don't need new wheels. An
  sdist is also uploaded so other platforms can compile from source. Uploaded with PyPI trusted publishing (GitHub
  environment `pypi-rs`).
- **`@lawsafrica/bluebell-wasm`**: the wasm tests run first, then `wasm-pack build --target web` produces the package
  and `npm publish` uploads it with provenance. The `--target web` build is published because the docs site loads it
  directly in the browser with no bundler, and it also works when consumed through a bundler (see
  `crates/bluebell-wasm/README.md`).

## Manual fallback

If the workflow is unavailable, each artifact can be published by hand:

```sh
# bluebell-akn
python -m build && twine upload dist/*

# bluebell-akn-rs (current platform only)
cd crates/bluebell-python && maturin build --release && maturin upload

# @lawsafrica/bluebell-wasm
cd crates/bluebell-wasm
wasm-pack test --node
wasm-pack build --release --target web --scope lawsafrica
npm publish pkg/ --access public
```

Note for macOS with a Homebrew rust installed: wasm builds need the rustup
toolchain first on `PATH` (see `crates/bluebell-wasm/README.md`).
