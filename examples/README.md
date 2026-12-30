# Falcon Examples

Ten standalone, runnable Falcon projects demonstrating every core area of the language, standard library, memory model, verification engine, and concurrency runtime. Each directory has its own mandatory `falcon.yaml` manifest and `src/main.fc` entry file.

| # | Example | What It Demonstrates | Command |
|---|---|---|---|
| 01 | [`01_hello`](01_hello/) | Minimal project layout, `falcon.yaml`, `println` | `falcon run examples/01_hello` |
| 02 | [`02_basics`](02_basics/) | Semicolon-free syntax, multi-file local modules, inference, defaults & named args, loops, capturing closures, format specifiers | `falcon run examples/02_basics` |
| 03 | [`03_structs_enums_match`](03_structs_enums_match/) | `struct`, `impl`, `trait`/`impl Trait for T`, `enum` (unit, tuple, struct variants), tuples, `match` ranges/OR patterns, `is` predicate | `falcon run examples/03_structs_enums_match` |
| 04 | [`04_collections_algo`](04_collections_algo/) | Zero-GC `FlatArr<T>`, `MapI64`, `SetI64`, generational `Pool<T>` + `Handle`, `StringBuilder`, FNV-1a hashing, sort & binary search | `falcon run examples/04_collections_algo --release` |
| 05 | [`05_auto_memory`](05_auto_memory/) | Automatic escape-safe checkpointing verified live with `rt_stack_used()` and `rt_heap_alloc_count()` (`0` heap allocations) | `falcon run examples/05_auto_memory --release` |
| 06 | [`06_error_handling`](06_error_handling/) | `.Ok`/`.Err`/`.Some`/`.None` dot-shorthand, `let ... else`, `if let`, `??` coalescing chains, `core.strconv`, `assert`, `eprintln` | `falcon run examples/06_error_handling` |
| 07 | [`07_async_await`](07_async_await/) | Zero-heap stackless `async fun`, prefix `await` & postfix `.await`, `async_yield`, `poll_once`, `block_on` | `falcon run examples/07_async_await --release` |
| 08 | [`08_systems_lowlevel`](08_systems_lowlevel/) | `#[repr(C)]`, `union`, raw pointers, `unsafe` volatile MMIO (`core.ptr`), explicit SIMD (`core.simd`), `core.math`, `core.sys`, `Instant` | `falcon run examples/08_systems_lowlevel --release` |
| 09 | [`09_verification_effects`](09_verification_effects/) | Static effects (`![pure, no_alloc]`), `requires`/`ensures`/`invariant`, refinement types (`where`), `core.contracts`, `core.verify` BFS model checker & property shrinking | `falcon run examples/09_verification_effects` |
| 10 | [`10_concurrency_workers`](10_concurrency_workers/) | Isolated OS-thread `worker fun`/`spawn`/`send`/`receive`/`join` and bounded MPMC `core.channel` | `falcon run examples/10_concurrency_workers` |

## Extra Verification & Tooling Commands

```bash
# Type-check and export SMT-LIB2 proof obligations (QF_LIA, compatible with Z3/CVC5)
falcon check examples/09_verification_effects --emit-smt

# Format check all examples
falcon fmt --check examples

# Build with ThinLTO or Full LTO
falcon build examples/04_collections_algo --release --lto
```

> **Windows note:** Native linking requires LLVM `clang` in `PATH` (or `C:\Program Files\LLVM\bin`) and Visual Studio C++ Build Tools (MSVC linker/CRT).
