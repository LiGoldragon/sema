# Sema v0 — independent Astra lane

An incomplete Rust prototype of the approved Sema v0 typed Markdown tree. The Rust
library has no dependencies. `src/lib.rs` defines Document, all Block and Run
variants, Language, Place, Outline, Edit, Error/Refusal, and the Composable,
Printable and Structural traits. Memory is the typed tree, with no original
Markdown or trivia cache. `src/main.rs` is a read/print diagnostic edge.

## Build and test

Run from this lane; its Nix check uses the configured remote builder:

```sh
nix build 'path:/git/worktrees/sema-v0-astra-93ed8c#checks.x86_64-linux.sema-v0' \
  --no-link --no-update-lock-file --print-out-paths -L
```

The flake locks the existing nixpkgs store input by NAR hash. The derivation
builds only Cargo.toml, Cargo.lock, src/, and tests/rust.rs; evidence and the
Python prototype are excluded from its source. It runs `cargo test --locked
--offline` and `cargo build --locked --offline --release` remotely.

The result provides `bin/sema-v0 print [file]` and `bin/sema-v0 tree [file]`.
Without a file they read stdin. `tree` is Rust Debug diagnostics, not Datom.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/rust_fixture_evidence.py "$out/bin/sema-v0"
```

The immutable fixtures are read only. This harness verifies their provenance
SHA-256, records strict whole-file refusals, then explicitly extracts each body
outside the Document API. The body-only projection is tested separately.

## Structural behavior

- Place is the exact typed heading-title path, from the document root. The
  empty Place selects the document. Total code/reference queries collect all matching section subtrees; missing
  paths return empty vectors. Editing requires one uniquely resolved section. Sections inside list/quote containers contribute titles
  normally; containers do not introduce names.
- Outline has an empty-title synthetic document root. Depth zero or negative has no
  children; depth one includes only the root sections. Depth wraps i64.
- Code and references recursively visit the selected section. References also
  include references in its own title, nested inline runs, and table cells.
- Search is case-sensitive literal substring search, limited to the named
  Kind; results are unique Places in document order. Reference search covers
  labels and destinations. The empty pattern matches every occurrence of its
  Kind. It is not a regex operation.
- Insert appends an immediate block to the selected section. Replace and Remove
  require one exact immediate old block. Edits validate projection first, then
  mutate the document atomically and return its new value. A refusal leaves
  the document unchanged.

## Fidelity and accepted Markdown profile

The typed shape is implemented; this is a deliberately bounded Markdown
reader/printer, not a CommonMark/GFM-conformance claim.

Accepted: ATX headings, paragraphs, backtick code spans, `*`/`_` emphasis and
strong emphasis, inline links, fenced code in the declared languages, bullet
lists with one block per item, quotes, and unaligned pipe tables. Mermaid is
Code with Language::Mermaid, the figure distinction in the approved shape.

Printing is canonical: UTF-8 with LF, a final newline for a nonempty document,
one blank line between blocks, headings from tree depth, `*` emphasis, `**`
strong, `-` bullets, backtick fences, and explicit table headers. Soft line
breaks become spaces; blank-line counts, marker choice, CRLF, and absolute or
skipped input heading depths are presentation data and normalize. A plain
fence has an empty language tag. Language labels are exact lower-case names.

All actual inline Markdown targets, including anchors and relative paths, are
retained as exact Target::Url strings. No Markdown target is guessed into Place.
This is a provisional implementation boundary pending the living's ruling.
A programmatic Target::Place returns Unsupported from the current fallible
printer. It has no invented edge encoding. This is an explicit gap against the
approved total Printable signature, not a completed implementation.

The full fixture files begin with YAML front matter (`description` and
`dependencies` between `---`). The approved tree has no metadata variant.
Strict whole-file composition refuses it. The fixture adapter is outside the
library and never inserts metadata into Words or retains it in Document.

Explicit refusals cover YAML front matter/thematic breaks, unknown fence
languages, ordered numbering, multiple blocks per list item, images, HTML,
autolinks, entity syntax, strikethrough, reference-style links, link titles,
indented code, lazy container continuations without explicit markers, hard breaks,
Setext headings, table alignment and malformed
fences/tables/inline delimiters. Literal special characters use backslash
escapes. The inline grammar is a bounded recursive profile rather than the
full CommonMark delimiter algorithm; complex same-marker nesting may be
refused. Compose, print and edits refuse nesting over 64 with explicit errors.
The total outline/code/references/search signatures use iterative traversal, inline reading
and cloning. Very large inputs have no byte budget yet; derived Rust equality
and destruction retain their usual recursive behavior for hand-built values.

Printing verifies `compose(printed) == tree` and returns Error for trees it
cannot represent exactly (for example, adjacent Words runs, empty tables,
empty statements, some marker nesting, or over-six-level heading trees).
Thus arbitrary hand-built trees may be unprintable; successful printing
always guarantees typed equality. Byte-for-byte reproduction is not claimed
outside measured canonical fixtures. Error carries kind, line and detail;
projection errors use line zero because a tree has no source location.

## Implementation boundaries

Rust types are hand-written and not claimed generated equivalents of the scaffold Ethos. Ethos generation
and Datom derive integration are not included in this standalone lane; no new
Sema v1 ontology or metadata schema is introduced. `Depth(i64)`, `Title(Text)`, Pattern and Place are named types. Code carries
structured Text; Markdown fences compose to literal Words (empty fences to
empty Text). Richly annotated code Text may be unprintable and is covered by an
explicit negative test. No persistent
store, deployment or merge is provided.

`sema/` and `tests/fixture_evidence.py` are the frozen Python prototype used for
the initial body-only milestone. They are excluded from the Rust deliverable
and Nix check. Only the Rust implementation is the current deliverable.

See `evidence/CONTRACT-GAPS.md` for the current signature/domain inventory and
`evidence/REPORT.md`, the build log, Rust fixture JSON, and source manifest
for the tested candidate and fidelity measurements.
