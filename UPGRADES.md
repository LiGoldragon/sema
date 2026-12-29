# Upgrades

## 0.2.0

The declarations are now in `logos/`, and Logos Zero 55.0.0 generates the
five Libraries together instead of Ethos Zero 32.4.0 generating each alone.
Libraries import their own crate's generated types from the declaring sibling.
Datom Codec 0.43.0 and Protos 0.38.0 match the generator's pins. The generated
positional derive is `Compositional`, and String newtypes gain archived
ordering and Datom Codec's `Keying`.

**Breaking:** the public Rust variant `ProgrammingLanguage::Ethos` is now
`ProgrammingLanguage::Logos`. A Markdown code fence for the language uses
`logos` instead of `ethos`; update the fence tag in a document read by Sema.
The Datom variant name changes from `Ethos` to `Logos` in a typed CodeBlock.

The five Libraries now have generated `DIGEST` constants, with no prior
values. Signal 20.0.1 supplies their type and composition. Sema's translator
has no Signal greeting or running peer to upgrade.

| Library | Previous digest | New digest |
|---|---|---|
| `document` | none | `ContractDigest(6277924146227982780)` |
| `markdown` | none | `ContractDigest(3194901270518757782)` |
| `module` | none | `ContractDigest(5851359117254441465)` |
| `reading` | none | `ContractDigest(-3957523986746207490)` |
| `translation` | none | `ContractDigest(-3258973701367643406)` |
