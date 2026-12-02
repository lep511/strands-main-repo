# Rust Strands SDK

Rust agents built with the [Strands Agents SDK](https://strandsagents.com/) and Amazon Bedrock.

## Agents

| Binary | Description |
|---|---|
| `rust-strands-sdk` (default) | Debugging agent — analyzes bug reports, traces root causes, and proposes minimal fixes. |
| `vector_database` | Researches and compares the top vector databases by pricing and limits. |

## Prerequisites

- Rust 2024 edition
- AWS credentials configured with access to Amazon Bedrock (`us.anthropic.claude-opus-4-6-v1`)

## Usage

```bash
# Run the debugging agent (default)
cargo run

# Run the vector database comparison agent
cargo run --bin vector_database
```

## Test files

| File | Description |
|---|---|
| `original_buggy_app.py` | Python inventory system with 5 intentional bugs — used as input for the debugging agent. |
| `buggy_app.py` | The same file after the debugging agent found and fixed all bugs. |

### Bugs in `original_buggy_app.py`

1. **`load_inventory`** — `quantity` and `price` are stored as strings instead of `int`/`float`.
2. **`apply_discount`** — accesses `"category"` key that may not exist on items loaded from file, causing `KeyError`.
3. **`find_low_stock`** — compares string to int (`"10" < 5`) when inventory is loaded from file.
4. **`remove_items`** — `del inventory[item]` raises `KeyError` on missing keys.
5. **`merge_inventories`** — `merged = inv_a` aliases instead of copying, mutating the original; items from `inv_b` are also assigned by reference.

## Project structure

```
src/
├── main.rs                    # Debugging agent
└── bin/
    └── vector_database.rs     # Vector database comparison agent
original_buggy_app.py          # Test input (with bugs)
buggy_app.py                   # Agent output (fixed)
```
