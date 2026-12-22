# Diff Details

Date : 2026-12-20 12:01:30

Directory /home/Waterantonio103/Documents/Code/redis-server

Total : 37 files,  53 codes, 4 comments, 6 blanks, all 63 lines

[Summary](results.md) / [Details](details.md) / [Diff Summary](diff.md) / Diff Details

## Files
| filename | language | code | comment | blank | total |
| :--- | :--- | ---: | ---: | ---: | ---: |
| [.codecrafters/compile.sh](/.codecrafters/compile.sh) | Shell Script | 2 | 7 | 3 | 12 |
| [.codecrafters/run.sh](/.codecrafters/run.sh) | Shell Script | 2 | 7 | 3 | 12 |
| [COMMAND\_ADD\_GUIDE.md](/COMMAND_ADD_GUIDE.md) | Markdown | 9 | 0 | 0 | 9 |
| [Cargo.lock](/Cargo.lock) | TOML | 408 | 2 | 58 | 468 |
| [Cargo.toml](/Cargo.toml) | TOML | 11 | 0 | 2 | 13 |
| [README.md](/README.md) | Markdown | 0 | 0 | 1 | 1 |
| [codecrafters.yml](/codecrafters.yml) | YAML | 2 | 8 | 2 | 12 |
| [src/codec/decode.rs](/src/codec/decode.rs) | Rust | 282 | 10 | 61 | 353 |
| [src/codec/encode.rs](/src/codec/encode.rs) | Rust | 190 | 9 | 25 | 224 |
| [src/codec/mod.rs](/src/codec/mod.rs) | Rust | 3 | 0 | 0 | 3 |
| [src/codec/resp\_types.rs](/src/codec/resp_types.rs) | Rust | 108 | 5 | 30 | 143 |
| [src/commands/cmd\_packager.rs](/src/commands/cmd_packager.rs) | Rust | 103 | 8 | 21 | 132 |
| [src/commands/command\_types.rs](/src/commands/command_types.rs) | Rust | 97 | 5 | 19 | 121 |
| [src/commands/mod.rs](/src/commands/mod.rs) | Rust | 3 | 0 | 0 | 3 |
| [src/commands/response\_builder.rs](/src/commands/response_builder.rs) | Rust | 259 | 23 | 27 | 309 |
| [src/datastore/logic.rs](/src/datastore/logic.rs) | Rust | 18 | 0 | 5 | 23 |
| [src/datastore/mod.rs](/src/datastore/mod.rs) | Rust | 1 | 0 | 0 | 1 |
| [src/main.rs](/src/main.rs) | Rust | 55 | 4 | 3 | 62 |
| [your\_program.sh](/your_program.sh) | Shell Script | 6 | 15 | 4 | 25 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/.codecrafters/compile.sh](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/.codecrafters/compile.sh) | Shell Script | -2 | -7 | -3 | -12 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/.codecrafters/run.sh](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/.codecrafters/run.sh) | Shell Script | -2 | -7 | -3 | -12 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/COMMAND\_ADD\_GUIDE.md](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/COMMAND_ADD_GUIDE.md) | Markdown | -9 | 0 | 0 | -9 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/Cargo.lock](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/Cargo.lock) | TOML | -408 | -2 | -58 | -468 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/Cargo.toml](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/Cargo.toml) | TOML | -11 | 0 | -2 | -13 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/README.md](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/README.md) | Markdown | 0 | 0 | -1 | -1 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/codecrafters.yml](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/codecrafters.yml) | YAML | -2 | -8 | -2 | -12 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/decode.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/decode.rs) | Rust | -282 | -10 | -61 | -353 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/encode.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/encode.rs) | Rust | -183 | -8 | -26 | -217 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/mod.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/mod.rs) | Rust | -3 | 0 | 0 | -3 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/resp\_types.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/codec/resp_types.rs) | Rust | -108 | -4 | -30 | -142 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/cmd\_packager.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/cmd_packager.rs) | Rust | -101 | -8 | -21 | -130 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/command\_types.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/command_types.rs) | Rust | -88 | -5 | -16 | -109 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/mod.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/mod.rs) | Rust | -3 | 0 | 0 | -3 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/response\_builder.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/commands/response_builder.rs) | Rust | -245 | -21 | -26 | -292 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/datastore/mod.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/datastore/mod.rs) | Rust | 0 | 0 | -1 | -1 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/main.rs](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/src/main.rs) | Rust | -53 | -4 | -4 | -61 |
| [/home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/your\_program.sh](//home/Waterantonio103/Documents/VSCODE/code/codecrafters-redis-rust/your_program.sh) | Shell Script | -6 | -15 | -4 | -25 |

[Summary](results.md) / [Details](details.md) / [Diff Summary](diff.md) / Diff Details