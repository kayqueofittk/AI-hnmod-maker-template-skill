# Rust variable examples

These snippets demonstrate Rust variable syntax only. They are not a mod, do not call the Starling API, and are not a complete buildable project.

## Immutable bindings

Bindings are immutable by default:

```rust
let mod_enabled = true;
let player_count: u32 = 3;
let resource_id = "example:resource";
```

## Mutable bindings

Use `mut` when a binding must change:

```rust
let mut current_tick: u64 = 0;
current_tick += 1;
```

## Constants

Use `const` for a compile-time constant and provide its type:

```rust
const MAX_PARTICLES: usize = 2_048;
```

## Shadowing

A new `let` can reuse a name to bind a transformed value:

```rust
let port = "25565";
let port: u16 = port.parse().expect("valid port number");
```
