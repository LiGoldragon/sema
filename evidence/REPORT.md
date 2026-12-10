# Independent Astra Sema v0 evidence

Flow 88a531, exact lane `/git/worktrees/sema-v0-astra-93ed8c`; source custody
lock 26033 reported by the parent. No commit, fixture mutation, deployment,
merge, or cross-lane implementation read/write was performed.

## Tested Rust candidate

Command:

```sh
nix build 'path:/git/worktrees/sema-v0-astra-93ed8c#checks.x86_64-linux.sema-v0' \
  --no-link --no-update-lock-file --print-out-paths -L
```

- Remote builder: `ssh-ng://nix-ssh@prometheus.goldragon.criome`.
- Check derivation: `/nix/store/39ndw2ry07y5jydj3bip19h9gsah70ss-sema-v0-0.1.0.drv`.
- Filtered tested source: `/nix/store/6pij1fgdqq4phjcfd2zrv04zihq8zwgg-source`.
- Output: `/nix/store/p11y1nwpan73a8s68d5gifn8g9zva42i-sema-v0-0.1.0`.
- `cargo test --locked --offline`: **47 passed, 0 failed**.
- `cargo build --locked --offline --release`: passed.
- Build log: `rust-build.log`.

The source filter includes only Cargo.toml, Cargo.lock, src/ and tests/rust.rs.
`SOURCE-SHA256SUMS` ties the lane source and auxiliary evidence harness to
content identities; `TESTED-SOURCE-SHA256SUMS` records the immutable tested
source. The README/report can change independently of the tested derivation.

Coverage includes every Block/Run category and language, Unicode, exact Url
targets and typed Place projection negatives, tables and recursive references, outline depth, kind-constrained
literal search, duplicate/missing section paths, duplicate exact-old blocks,
insert/replace/remove, transactional refusal, quote/list nesting, skipped
heading depths, escaped inline content, fence collisions, CRLF, malformed
input and unsupported semantic forms. This is not exhaustive Markdown
conformance or a fuzz audit.

## Immutable module fixtures

Source fixture repository revision: `710c9e74c13599be65b3bea171fced83983cc386`.
Provenance and SHA-256 are checked from its immutable `fixtures/SOURCES.tsv`.

Command:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/rust_fixture_evidence.py \
  /nix/store/p11y1nwpan73a8s68d5gifn8g9zva42i-sema-v0-0.1.0/bin/sema-v0
```

| Fixture | Full | YAML through closing delimiter | Remaining body including separator | Postseparator body / print |
|---|---:|---:|---:|---:|
| psyche-belief `vision/long-sema.md` at 738727d | 428 | 145 | 283 | 282 |
| mind-belief `knowledge/psyche.md` at caf08a7 | 243 | 76 | 167 | 166 |

All counts are bytes. The 283/167 remaining-body projections compose into the
same trees but canonical printing omits their one leading blank separator
byte: their byte equality is **false**. The explicitly postseparator 282/166
projections print byte-exactly: their equality is **true**. Both input boundaries
are measured by the fixture harness; neither is a full-file success.
Psyche has 3 Statements / 3 Words; Mind has 1 Statement / 6 Words / 5 Code runs.

**Strict full-file composition refuses both at line 1. Full-file byte equality
is false.** Both files have a four-line YAML envelope with `description` and
`dependencies`, absent from the approved Block type. The external fixture
adapter removes this envelope and the leading separator blank line; it is not
a capability of Document. `rust-fixtures.json` records the exact envelopes.
Both body-boundary printed results recompose to the identical typed tree and print
idempotently. Debug tree files and printed body artifacts are alongside it.

## Limits and unresolved decisions

The remaining full-module obstacle is an approved shape for metadata; none has
been added here. The canonical profile and explicit unsupported forms are
listed in README.md. Presentation trivia is intentionally not retained.
Hand-authored valid type shapes may be unprintable; the printer detects this
with a typed roundtrip check rather than returning silently changed structure.
The invented local Place link encoding has been removed. All actual Markdown
targets stay Url, provisionally; typed Place printing explicitly refuses. The
synthetic outline root is a documented machine choice, not new approved vision. Rust is hand-written rather than generated
from Ethos, and Datom derive integration is absent. No source-byte limit or
full Markdown conformance claim is made.

The earlier Python-only milestone is retained as prototype evidence, excluded
from the Rust deliverable. The Rust results supersede it for implementation.

## Review regression pass

Five independently reported defects received focused regression tests: exact-run
backtick span closure, preservation of backslashes before nonpunctuation, empty
first/last table cells, explicit refusal of unmarked lazy container continuation,
and literal intraword underscores. The code-span regression additionally exposed
a backtick-span/fence ambiguity; backtick fence info now excludes backticks.
Print/edit entry points preflight tree depth iteratively; total outline, code,
references and search use iterative block/inline traversal and title cloning. Public hand-built
trees still have standard Rust derived equality/destruction behavior. Audit
disposition and published-stack integration assessment remain pending.

## Typed corrections and remaining contract gaps

Depth now wraps i64, Title is a distinct wrapper over Text, and Code carries
structured Text. Total code/reference queries collect all matching subtrees,
returning empty vectors for absent paths and counting each actual block once.
These operational choices and the other implementation decisions are inventoried
in `CONTRACT-GAPS.md`. The whitespace/punctuation emphasis regression now
preserves literal spaced markers and intraword underscores.

Printable still returns Result rather than the approved total Markdown. Typed
Place and richly annotated Code.Text have preserved explicit negative tests.
This remains an incomplete prototype, not a solved total-print contract.

## Actual published generator assessment — supplied by Core

Core reported an unchanged-schema Check/Generate probe using Ethos 19.3.1
candidate `bca699f7753624b0447433c2cb5033c47ef573fd`, executable package
`/nix/store/i7rd1cj6ybncpyk1d90w7nwzy1l7bmrs-ethos-zero-19.3.1`. Both schema
checks/generations refused; no Rust was generated:

- `document.ethos:30:28`: Conceptual TraitWanted.Depth — capability input wants
  a trait, but Depth is concrete.
- `markdown.ethos:5:42`: Conceptual Undeclared.Error.

Core's evidence pointer is
`/home/li/primary/flows/685c73/evidence/sema-probe-19.3.1.txt`. This is attributed
tooling evidence, not a claim this lane ran that probe. Earlier published
pins assessed were Ethos19.3.0@5f3192, Datom0.33.1@5cd6219, Protos0.33.0@3c7ade3;
actual derive macros are Datomizable and Composing. No invented capability
traits, Error schema, shim, or vision edit was added to bypass these failures.
Generated-stack integration therefore remains blocked on authoritative schema
resolution. The independent 47-test Rust prototype is evidence only.

## Final bounded-delimiter regression

The three reported nested same-marker forms (`*a *b* c*`, `_a _b_ c_`,
`**a **b** c**`) now return Unsupported before composing a tree. The reader
refuses an intervening unescaped same-width opener instead of assigning its
closer to the outer run. Nearby whitespace-separated and escaped literal
markers still compose and roundtrip. This is a bounded refusal, not a claim
to implement the full CommonMark nesting algorithm.

A subsequent proposed shared schema packet (separate ReadRefusal/EditRefusal
and vector outline without synthetic root) remains INFERRED/PENDING LIVING
according to Core; its exact revision is awaited. This lane has not edited
the scaffold independently or treated that pending packet as approved.
