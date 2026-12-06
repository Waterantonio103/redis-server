# Diff Details

Date : 2026-12-06 01:12:22

Directory /home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust

Total : 33 files,  182 codes, 12 comments, 32 blanks, all 226 lines

[Summary](results.md) / [Details](details.md) / [Diff Summary](diff.md) / Diff Details

## Files
| filename | language | code | comment | blank | total |
| :--- | :--- | ---: | ---: | ---: | ---: |
| [.codecrafters/compile.sh](/.codecrafters/compile.sh) | Shell Script | 2 | 7 | 3 | 12 |
| [.codecrafters/run.sh](/.codecrafters/run.sh) | Shell Script | 2 | 7 | 3 | 12 |
| [COMMAND\_ADD\_GUIDE.md](/COMMAND_ADD_GUIDE.md) | Markdown | 8 | 0 | 0 | 8 |
| [Cargo.lock](/Cargo.lock) | TOML | 408 | 2 | 58 | 468 |
| [Cargo.toml](/Cargo.toml) | TOML | 11 | 0 | 2 | 13 |
| [README.md](/README.md) | Markdown | 0 | 0 | 1 | 1 |
| [codecrafters.yml](/codecrafters.yml) | YAML | 2 | 8 | 2 | 12 |
| [src/codec/decode.rs](/src/codec/decode.rs) | Rust | 282 | 10 | 61 | 353 |
| [src/codec/encode.rs](/src/codec/encode.rs) | Rust | 128 | 7 | 21 | 156 |
| [src/codec/mod.rs](/src/codec/mod.rs) | Rust | 3 | 0 | 0 | 3 |
| [src/codec/resp\_types.rs](/src/codec/resp_types.rs) | Rust | 95 | 2 | 27 | 124 |
| [src/commands/cmd\_packager.rs](/src/commands/cmd_packager.rs) | Rust | 101 | 8 | 21 | 130 |
| [src/commands/command\_types.rs](/src/commands/command_types.rs) | Rust | 34 | 2 | 7 | 43 |
| [src/commands/mod.rs](/src/commands/mod.rs) | Rust | 3 | 0 | 0 | 3 |
| [src/commands/response\_builder.rs](/src/commands/response_builder.rs) | Rust | 157 | 13 | 21 | 191 |
| [src/main.rs](/src/main.rs) | Rust | 45 | 7 | 4 | 56 |
| [your\_program.sh](/your_program.sh) | Shell Script | 6 | 15 | 4 | 25 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/.codecrafters/compile.sh](//home/Waterantonio103/Documents/codecrafters-redis-rust/.codecrafters/compile.sh) | Shell Script | -2 | -7 | -3 | -12 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/.codecrafters/run.sh](//home/Waterantonio103/Documents/codecrafters-redis-rust/.codecrafters/run.sh) | Shell Script | -2 | -7 | -3 | -12 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/Cargo.lock](//home/Waterantonio103/Documents/codecrafters-redis-rust/Cargo.lock) | TOML | -408 | -2 | -58 | -468 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/Cargo.toml](//home/Waterantonio103/Documents/codecrafters-redis-rust/Cargo.toml) | TOML | -11 | 0 | -2 | -13 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/README.md](//home/Waterantonio103/Documents/codecrafters-redis-rust/README.md) | Markdown | 0 | 0 | -1 | -1 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/codecrafters.yml](//home/Waterantonio103/Documents/codecrafters-redis-rust/codecrafters.yml) | YAML | -2 | -8 | -2 | -12 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/decode.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/decode.rs) | Rust | -279 | -10 | -61 | -350 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/encode.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/encode.rs) | Rust | 0 | 0 | -1 | -1 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/mod.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/mod.rs) | Rust | -3 | 0 | 0 | -3 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/resp\_types.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/codec/resp_types.rs) | Rust | -62 | -2 | -18 | -82 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/cmd\_packager.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/cmd_packager.rs) | Rust | -101 | -8 | -21 | -130 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/command\_types.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/command_types.rs) | Rust | -34 | -2 | -7 | -43 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/mod.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/mod.rs) | Rust | -3 | 0 | 0 | -3 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/response\_builder.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/commands/response_builder.rs) | Rust | -149 | -10 | -18 | -177 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/src/main.rs](//home/Waterantonio103/Documents/codecrafters-redis-rust/src/main.rs) | Rust | -43 | -5 | -4 | -52 |
| [/home/Waterantonio103/Documents/codecrafters-redis-rust/your\_program.sh](//home/Waterantonio103/Documents/codecrafters-redis-rust/your_program.sh) | Shell Script | -6 | -15 | -4 | -25 |

[Summary](results.md) / [Details](details.md) / [Diff Summary](diff.md) / Diff Details