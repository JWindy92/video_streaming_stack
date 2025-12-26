## Initialze Rust project
```
## check versions ##
rustc --version
cargo --version

## update to latest stable ##
rustup update stable

## add useful tools ##
rustup component add rustfmt clippy

## create rust project ##
cargo new rust-streamer
```

## Common rust commands

### build (debug)
```cargo build```

### optimized build
```cargo build --release```

### run
```cargo run```

### run with args
```cargo run -- --file sample.mp4 --start 0 --end 1000000```


## Run streamer CLI
```
./target/release/rust-streamer --file ../videos/sample.mp4 --start 0 --end 131072 > out.mp4
```

