To create a new project type from this directory

```bash
cargo new projects/my-project
```

or like this for library code (no main method)

```bash
cargo new projects/my-library --lib
```

Sharing Dependencies (Global "Environment")

You can define dependencies once in the root Cargo.toml and have member projects inherit them. 

* In root Cargo.toml:

[workspace.dependencies]
serde = "1.0"

* In projects/project_1/Cargo.toml

[dependencies]
serde = { workspace = true }

Running Commands
You can now manage the entire container with single commands from the root:

Test everything: cargo test runs unit tests across all projects in the workspace.
Run a specific project: cargo run -p project_1.
Check everything for errors: cargo check --workspace. 

Referencing utils in your other projects
Once created, you can link your exercises to this library. In projects/project_1/Cargo.toml, add it as a path dependency: 
toml

[dependencies]
utils = { path = "../../utils" }