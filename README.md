<img src="https://raw.githubusercontent.com/oaktree-scm/.github/main/headers/api.svg">

# api

The contract between the programs of Oak: what they send each other and what it means. [Oak](https://github.com/oaktree-scm) is a source control server: source code, reviews, issues, pipelines and releases in one program.

| Crate | What is in it |
|---|---|
| `oaktree-api` | Every operation with its input, output, permission and errors; what a caller signs |
| `oaktree-protocol` | The packs in which objects travel, and the headers around them |

An operation is declared once:

```rust
operation! {
    "org.get" Get "/v1/orgs/{org}" "Show an organization"
    struct GetOrg {}
    org ReadOrg => Org
}
```

The server must implement exactly this list, and the `oak` command and its tools for agents are made from it. If one side misses an operation, it does not compile. Programs that talk to Oak need this repository, not the server's.

## Work on it

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
```

The tests use [cargo-nextest](https://nexte.st). The source has no `unsafe` code and no comments; [guard](https://github.com/oaktree-scm/guard) makes the build refuse both.

Oak is version 0.1 and has not been used in production. No license has been chosen yet, so the usual copyright rules apply. Found a security problem? [Report it privately](https://github.com/oaktree-scm/.github/blob/main/SECURITY.md).
