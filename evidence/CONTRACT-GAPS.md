# Current contract status

This lane remains an incomplete prototype, not the complete approved stack.

## Corrected typed and signature domains

- Depth is i64 (Datom Integer's Rust domain), rather than usize.
- Title is a distinct Title(Text); Section and Outline use it.
- Code holds structured Text. Fence input is literal Words, or empty Text.
- Code and reference queries return total vectors. Missing Place yields empty;
  duplicate exact Place paths collect all matching subtrees once per actual
  block in document order. Edits still require a unique section.
- Markdown link targets remain exact Url strings, anchors included. The
  invented #sema: conversion was removed. Programmatic Place printing is a
  preserved Unsupported negative case, pending a ruling.

## Outstanding contract work

- Printable currently returns Result<Markdown, Error>, not the approved total
  Markdown. Typed Place, rich annotated Code.Text, some public hand-built
  structures, and depth limits expose negative cases. This gap is neither
  hidden by a panic nor solved by silently changing the meaning.
- Rust types are hand-written. Text remains a Vec<Run> Rust alias; generated
  nominal Text and the exact authored schema still need actual generator
  assessment. No equivalence with a String is claimed.
- Ethos generation, generated archive traits, and Datom derives/typed Datom
  roundtrips remain pending actual published tooling assessment. No substitute
  macros or compatibility shim has been introduced.
- Strict full-module Markdown with YAML metadata is refused; body-only
  projections are separate evidence. No metadata type has been invented.

## Provisional operational choices, not added approved vision

- Outline uses an empty Title synthetic document root; Depth <= 0 gives no
  children. Original heading-number gaps normalize to tree depth.
- Queries traverse containers transparently and sections by exact typed title
  paths. No slug inference or new Markdown link syntax exists.
- Search is case-sensitive literal substring search, deduplicates returned
  Places, and searches link labels and destinations for References.
- Insert appends an immediate block. Replace/Remove match a unique exact
  immediate block; a refusal leaves the document unchanged.
- Text printing is canonical, with explicit supported Markdown profile and
  refusal boundaries. Code.Word content remains literal text inside a fence.
- Composition/printing/edit validation have depth 64; total queries traverse
  iteratively. There is no source-byte budget. Standard derived Rust equality
  and drop retain their ordinary behavior on arbitrary public hand-built data.
- Error and Refusal details are independent implementation choices permitted
  by the lane brief; errors carry kind, source line or zero, and detail.

The Rust diagnostic CLI is not an approved Datom interface. The Python
prototype is retained historical evidence and excluded from the Rust check.
