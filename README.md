# Dankgine

A 2D Verlet physics engine written in Rust that compiles to WebAssembly. It
simulates circles inside a round container and finds collisions with a quadtree.

## Demos

**[Try them in your browser](https://diego411.github.io/Dankgine/)**

The page is a single self-contained file, [`docs/index.html`](docs/index.html),
that also works offline. GitHub Pages serves it from `main`.

The scenes are in [`demos/src/scenes`](demos/src/scenes), the page around them
in [`demos/web`](demos/web). To rebuild `docs/index.html` after a change:

```sh
rustup target add wasm32-unknown-unknown # once
cd demos
cargo run -p bundler
```

## Tests

Run `cargo test` in `dankgine` for the engine, and `cargo test --release` in
`demos` for the scenes.
