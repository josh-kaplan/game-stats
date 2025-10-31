# Card Game Stats

This project is designed to simulate statistics for card games.

## Run locally 

```sh
cargo run --release --bin the-52-game -- 100000
```

Replace `100000` with the desired number of games to simulate.

## Build for Linux/musl

```sh
brew install zig
cargo install cargo-zigbuild
rustup target add aarch64-unknown-linux-musl
cargo zigbuild --release --target aarch64-unknown-linux-musl
```


## Benchmarks

| Machine      | vCPUs | Time (10M games) | Speedup vs 1 vCPU | Expected Time |
|--------------|-------|------------------|-------------------|---------------|
| c8g.medium   | 1     | 11.0s            | 1.0x (baseline)   | 11.0s ✓       |
| c8g.large    | 2     | 5.7s             | 1.9x ✓            | 5.5s ✓        |
| c8g.4xlarge  | 16    | 6.3-7.3s         | 1.5-1.7x ❌       | ~0.7s         |
| c8g.48xlarge | 192   | 10-12s           | ~1.0x ❌          | ~0.06s        |
| Apple M2 Max | 1     | 4.9s             | 1.0x (M2 baseline) | - |
| Apple M2 Max | 12    | 0.55s            | 8.9x ✓            | - |


# For 10,000,000 games

16 vCPU => 428.92ms 
64 vCPU => 144.49ms 3x speedup

Expected:
192 vCPU => 48 - 72 ms

Actual:
192 vCPU => 250.00ms

4.09s for 1,000,000,000 

10,000,000,000 => 35s 
100B => 350s 
1T => 3500s = 58 minutes

1B -> 4s
10B -> 35s
25B -> 86s