dora-manifest
==============================================================================

[`serde`](https://serde.rs) definitions to read and write
[`dora.yaml`](https://dora.rs) manifest files.


Description
------------------------------------------------------------------------------

This Rust crate contains various structs and enums to represent the contents of
a `dora.yaml` file. These definitions can be used with [`serde`](https://serde.rs)
and the [`serde_yaml`](https://crates.io/crates/serde_yaml) crate to read and write
Dora manifest files.

The crate supports parsing:
- `dora.yaml` - Package manifest defining nodes and dependencies
- `dataflow.yaml` - Dataflow graph definitions


Installation
------------------------------------------------------------------------------

```sh
cargo add dora-manifest
```


Usage
------------------------------------------------------------------------------

### Parsing a Dora manifest

```rust,no_run
use dora_manifest::Manifest;

// Parse from file
let manifest = Manifest::from_path("dora.yaml").unwrap();

// Access nodes
for node in &manifest.nodes {
    println!("Node: {}", node.name);
    if node.is_exported() {
        println!("  - exported");
    }
}

// Get exported nodes only
for node in manifest.exported_nodes() {
    println!("Exported: {}", node.name);
}

// Access dependencies
if let Some(deps) = &manifest.dependencies {
    for (alias, dep) in deps {
        println!("Dependency {}: {:?}", alias, dep.path);
    }
}
```

### Parsing a Dataflow graph

```rust,no_run
use dora_manifest::Dataflow;

let dataflow = Dataflow::from_path("dataflow.yaml").unwrap();

for node in &dataflow.graph {
    println!("Node instance: {}", node.id);
    if let Some((alias, proto_name)) = node.parse_proto() {
        match alias {
            Some(a) => println!("  proto: {}/{}", a, proto_name),
            None => println!("  proto: {}", proto_name),
        }
    }
}
```

### Creating manifests programmatically

```rust
use dora_manifest::{Manifest, Node, InputDef, OutputDef, DependencyInfo, Value};

let mut manifest: Manifest<Value> = Manifest::default();

// Create a node
let mut node = Node::new("my_node");
node.lang = Some("python".to_string());
node.export = Some(true);
node.entry = Some("./my_node.py".to_string());
node.inputs.push(InputDef::new("input1"));
node.outputs.push(OutputDef::new("output1"));

manifest.nodes.push(node);

// Serialize to YAML
let yaml = serde_yaml::to_string(&manifest).unwrap();
```


Data Structures
------------------------------------------------------------------------------

### Manifest

The top-level structure for `dora.yaml` files:

- `nodes`: List of node definitions
- `dependencies`: Map of dependency aliases to dependency info

### Node

A node definition with:

- `name`: Node name (required)
- `lang`: Programming language (e.g., "python", "rust")
- `export`: Whether the node is exported for use by other packages
- `entry`: Entry point file path
- `build`: Build command
- `inputs`: List of input definitions
- `outputs`: List of output definitions

### Dataflow

The dataflow graph structure for `dataflow.yaml` files:

- `graph`: List of node instances

### GraphNode

A node instance in the dataflow graph:

- `id`: Unique identifier for this instance
- `proto`: Reference to node prototype (e.g., "sender", "dep_alias/node_name")
- `inputs`: Input connections mapping input name to source


License
------------------------------------------------------------------------------

This project is licensed under either of

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)

- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.
