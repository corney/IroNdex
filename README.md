# Corrovia
**An experimental Rust-based engine for attribute-aware full-text search over
structured documents.**
Corrovia explores a split architecture in which documents are indexed ahead of
time and queried through a separate read-oriented service.

The primary goal is to combine attribute filtering with full-text search while
keeping index construction separate from query execution. The resulting index
database is intended to be deployed independently and used by a dedicated
search service.
Corrovia is an experimental project. Its APIs, index format, query language,
and internal architecture may change significantly as the design evolves.

## Name
`Corrovia` is a coined name inspired by two ideas:
- `corro-` evokes corrosion, rust, and metal;
- `via` means a path or way.
Together, the name suggests a path through indexed data: from structured
documents, through built indexes, to relevant search results. The metallic
association also provides an indirect reference to Rust, the language in which
the project is built.

## Getting started

New contributors: see [docs/ONBOARDING.md](docs/ONBOARDING.md) for prerequisites,
repo layout, architecture overview, and a day-one checklist.
