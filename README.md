# Falcon

**A native systems programming language — faster than Rust and Blood with smaller binaries, zero garbage collection, zero reference counting, zero general-purpose heap allocation, and zero lifetime annotations.**

Falcon compiles `.fc` programs directly to native machine code via LLVM using compiler-managed segmented data stacks and automatic escape-safe memory reclamation. On our 6-workload `--release` (`x86-64-v3`) benchmark suite, **Falcon finishes fastest overall with the smallest executable** — **`1.04×` faster than Rust** (`1.05×` wall clock), **`1.17×` faster than Blood** (`1.15×` wall clock), **`1.42×` faster on `matmul`**, **`~5.0×` lower runtime jitter** than Rust, and **`16.5%` smaller `.exe`** (`144.5 KB` vs `173.0 KB`) — while including built-in formal verification, zero-heap async, native OS-thread workers, and dramatically simpler memory ergonomics.

> **Version:** `0.1.0` · **Platform:** Windows 10/11 (`x64`) · **Distribution:** Binary SDK Installer (`.exe`) · **Source extension:** `.fc` · **Project manifest:** `falcon.yaml` · **License:** [Proprietary Binary SDK](LICENSE)  
> **Note:** Falcon is currently distributed as a prebuilt SDK installer (`.exe`). Compiler source code is not yet open-sourced.

---

## Benchmarks (`--release`, `x86-64-v3`)

> **Falcon `0.1.0` beats both Rust `1.100.1` and Blood `0.0.25` on total runtime, end-to-end wall clock, run-to-run stability, and binary size** — with zero GC, zero reference counting, and zero general-purpose heap allocation.

### Headline Summary

| Category | Falcon `0.1.0` | Rust `1.100.1` | Blood `0.0.25` | Winner |
|---|---:|---:|---:|---|
| **Total runtime** *(median)* | **`145.64 ms`** | `151.81 ms` *(+4.2%)* | `169.82 ms` *(+16.6%)* | **Falcon** (`1.04×` vs Rust · `1.17×` vs Blood) |
| **Wall clock** *(startup + full run)* | **`167.88 ms`** | `176.71 ms` *(+5.3%)* | `192.87 ms` *(+14.9%)* | **Falcon** (`1.05×` vs Rust · `1.15×` vs Blood) |
| **Executable size** *(`.exe`)* | **`144.5 KB`** *(`147,968 B`)* | `173.0 KB` *(`177,152 B`)* | `160.0 KB` *(`163,840 B`)* | **Falcon** (**−16.5%** vs Rust · **−9.7%** vs Blood) |
| **Runtime jitter** *(IQR on total)* | **`3.70 ms`** | `18.40 ms` | `7.93 ms` | **Falcon** *(~5.0× tighter than Rust)* |

### Visual Comparison *(lower is better)*

```text
Total Runtime (median of 15 runs, ms)
  Falcon 0.1.0   █████████████████     145.64 ms  ← fastest
  Rust 1.100.1   ██████████████████    151.81 ms
  Blood 0.0.25   ████████████████████  169.82 ms

End-to-End Wall Clock (startup + all 6 workloads, ms)
  Falcon 0.1.0   █████████████████     167.88 ms  ← fastest
  Rust 1.100.1   ██████████████████    176.71 ms
  Blood 0.0.25   ████████████████████  192.87 ms

Release Executable Size (.exe, KB)
  Falcon 0.1.0   █████████████████     144.5 KB   (147,968 B)  ← smallest
  Blood 0.0.25   ███████████████████   160.0 KB   (163,840 B)
  Rust 1.100.1   ████████████████████  173.0 KB   (177,152 B)
```

### Per-Workload Breakdown (`n=15` median)

| Workload | Falcon `0.1.0` | Rust `1.100.1` | Blood `0.0.25` | Falcon vs Rust | Falcon vs Blood | Checksum |
|---|---:|---:|---:|---:|---:|---|
| `matmul` *(256×256 × 4)* | **`18.92 ms`** | `26.91 ms` | `22.83 ms` | **1.42× faster** | **1.21× faster** | `4161600` (match) |
| `nbody` *(256 bodies × 20 steps)* | **`8.30 ms`** | `9.02 ms` | `8.44 ms` | **1.09× faster** | **1.02× faster** | `12729600` (match) |
| `sort_bsearch` *(16K × 10 + 200K)* | `18.11 ms` | **`13.69 ms`** | `37.01 ms` | `0.76×` *(Rust 1.32×)* | **2.04× faster** | `1651325787` *(`1651325771` Blood\*)* |
| `sieve` *(2M × 5)* | `60.50 ms` | `60.95 ms` | **`58.33 ms`** | **1.01×** *(tie)* | `0.96×` *(Blood 1.04×)* | `744665` (match) |
| `hash_probe` *(200K + 400K)* | `13.44 ms` | `13.31 ms` | **`13.07 ms`** | `0.99×` *(tie)* | `0.97×` *(tie)* | `20000100000` (match) |
| `loop_100m` *(100M LCG iters)* | `27.68 ms` | `27.67 ms` | **`27.66 ms`** | **`1.00×`** *(exact tie)* | **`1.00×`** *(exact tie)* | `1299220097` (match) |
| **Total (`total_ms` median)** | **`145.64 ms`** | `151.81 ms` | `169.82 ms` | **1.04× faster** | **1.17× faster** | — |
| **Wall clock (start → exit)** | **`167.88 ms`** | `176.71 ms` | `192.87 ms` | **1.05× faster** | **1.15× faster** | — |
| **Binary size (`.exe`)** | **`144.5 KB`** | `173.0 KB` | `160.0 KB` | **−16.5% smaller** | **−9.7% smaller** | — |

> **Methodology:** Windows 10/11 x64 (4 logical cores, Intel64 Family 6 Model 142) · **3 unmeasured warmup runs + 15 interleaved rotated rounds** (`F,R,B` → `R,B,F` → `B,F,R`…) · Checksums verified invariant across all 15 runs.  
> **Flags:** Falcon `--release` (`-O3`, `target_cpu: x86-64-v3`) · Rust `RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release` · Blood `blood build --release` *(Blood `0.0.25` has no `--target-cpu` flag; its default release build already matches `x86-64-v3`-class throughput on `loop_100m` and `matmul`)*.  
> **Notes:** Mathematically `sum(median(x_i)) != median(sum(x_i))` — sums of per-workload medians are `146.95 ms` (Falcon), `151.55 ms` (Rust), and `167.34 ms` (Blood). \*Blood's custom `bsearch_i64` differs by 16 on `sort_bsearch` (duplicate-key tie handling); all other checksums match identically.

<details>
<summary>Full statistical breakdown (<code>n=15</code>, median / min / max / IQR)</summary>

```text
--- Executable Sizes ---
Falcon: 147968 bytes (144.5 KB)
Blood:  163840 bytes (160.0 KB)
Rust:   177152 bytes (173.0 KB)

--- matmul ---
Falcon: med= 18.92  min= 16.89  max= 26.15  iqr= 1.01
Rust  : med= 26.91  min= 23.44  max= 53.39  iqr= 8.33
Blood : med= 22.83  min= 19.13  max= 33.43  iqr= 3.41

--- nbody ---
Falcon: med=  8.30  min=  7.82  max= 14.41  iqr= 0.26
Rust  : med=  9.02  min=  8.05  max= 20.67  iqr= 1.94
Blood : med=  8.44  min=  7.99  max= 19.60  iqr= 0.68

--- sort_bsearch ---
Falcon: med= 18.11  min= 16.82  max= 28.02  iqr= 1.28
Rust  : med= 13.69  min= 11.72  max= 21.55  iqr= 1.82
Blood : med= 37.01  min= 35.84  max= 47.93  iqr= 3.33

--- sieve ---
Falcon: med= 60.50  min= 58.49  max= 87.42  iqr= 2.10
Rust  : med= 60.95  min= 55.02  max= 93.83  iqr= 4.88
Blood : med= 58.33  min= 55.40  max= 71.88  iqr= 1.75

--- hash_probe ---
Falcon: med= 13.44  min= 12.01  max= 48.07  iqr= 1.42
Rust  : med= 13.31  min= 11.70  max= 17.61  iqr= 1.52
Blood : med= 13.07  min= 12.32  max= 18.54  iqr= 0.85

--- loop_100m (100,000,000 LCG iters: acc = (acc * 1103515245 + 12345 + i) & 2147483647) ---
Falcon: med= 27.68  min= 27.43  max= 36.05  iqr= 0.45
Rust  : med= 27.67  min= 27.41  max= 30.36  iqr= 0.32
Blood : med= 27.66  min= 27.46  max= 28.55  iqr= 0.28

--- total_ms (internal sum of 6 workloads per run) ---
Falcon: med=145.64  min=141.83  max=203.90  iqr= 3.70  (sum of medians: 146.95)
Rust  : med=151.81  min=139.60  max=237.42  iqr=18.40  (sum of medians: 151.55)
Blood : med=169.82  min=161.04  max=219.94  iqr= 7.93  (sum of medians: 167.34)

--- wall_ms (external process start to exit) ---
Falcon: med=167.88  min=162.34  max=247.06  iqr= 4.94
Rust  : med=176.71  min=160.80  max=298.65  iqr=20.33
Blood : med=192.87  min=181.59  max=277.61  iqr= 7.77
```

</details>

---

## Table of Contents

0. [Benchmarks (`--release`, `x86-64-v3`)](#benchmarks---release-x86-64-v3)

1. [Why Falcon? (How It Goes Beyond Rust)](#why-falcon-how-it-goes-beyond-rust)
2. [Key Features](#key-features)
3. [How Falcon Works](#how-falcon-works)
4. [Installation & Setup (`.exe` Installer)](#installation--setup-exe-installer)
5. [Quick Start](#quick-start)
6. [Language at a Glance](#language-at-a-glance)
7. [Complete Language Reference](#complete-language-reference)
   - [Keywords (42)](#keywords-42)
   - [Operators (39) & Delimiters](#operators-39--delimiters)
   - [Types & Primitives (18)](#types--primitives-18)
   - [Core Language Features](#core-language-features)
   - [Static Type Effects (`![...]`)](#static-type-effects-)
   - [Built-in Verification, Contracts & Refinements](#built-in-verification-contracts--refinements)
   - [Stackless Async / Await](#stackless-async--await)
   - [OS-Thread Concurrency & Sync](#os-thread-concurrency--sync)
   - [Low-Level Systems & Bare-Metal](#low-level-systems--bare-metal)
8. [Standard Library (`core.*`, 53 Modules)](#standard-library-core-53-modules)
9. [Project Manifest (`falcon.yaml`)](#project-manifest-falconyaml)
10. [CLI & Tooling Reference](#cli-reference)
11. [Examples (10 Runnable Projects)](#examples-10-runnable-projects)
12. [Current Limitations](#current-limitations)
13. [License](#license)

---

## Why Falcon? (How It Goes Beyond Rust)

Rust proved that memory-safe native programming does not need a garbage collector — but it asks developers to pay with **lifetime annotations (`'a`), borrow-checker friction, heap-heavy containers (`Vec`/`String`/`Box`), heap-pinned async executors, and external verification tools**. Falcon takes a different architecture from the ground up:

| Dimension | Rust | Falcon |
|---|---|---|
| **Lifetime annotations** | Required across structs, refs, traits, and APIs (`'a`, `'b`, `'static`) | **Zero lifetime syntax** — compiler manages regions and escapes automatically |
| **Default ownership ergonomics** | Strict manual move/borrow errors block everyday ref/value patterns; often pushes devs to `.clone()`, `Rc`, or `Arc` | **Zero-ownership by default** (auto-copy on reuse, alias-safe call snapshotting, escape promotion). Opt into strict manual move/borrow checks anytime with `--strict-ownership` |
| **Dynamic memory allocation** | General-purpose heap allocator (`malloc`/global allocator) for `String`, `Vec`, `HashMap`, `Box` | **Zero general-purpose heap** — dynamic strings, `FlatArr<T>`, `MapI64`, `SetI64`, `Pool<T>`, and worker buffers live on **segmented data stacks** (`0` heap allocations, zero GC, zero RC) |
| **Bulk deallocation & fragmentation** | Individual `free`/`Drop` calls across heap allocations | **O(1) automatic checkpoint rewind** reclaims entire scopes and loop iterations at once with zero fragmentation |
| **Built-in formal verification** | Not built into the language (requires third-party crates/tools such as Kani, Prusti, or Verus) | **First-class in the compiler:** `requires`/`ensures`/`invariant`, refinement types (`where`), static effect purity checks, built-in `QF_LIA` symbolic prover, `--emit-smt` for Z3/CVC5, and `core.verify` (BFS model checker + property testing with shrinking) |
| **Static effect system** | No built-in effect tags like `pure` or `no_alloc` | **Built-in `![...]` effect system** (`pure`, `io`, `alloc`, `panic`, `async`, `unsafe`, `mut`, `no_alloc`) with automatic fixed-point inference |
| **Async / Await** | Requires external runtime/executor (`tokio`, `async-std`), often `Box::pin` heap futures and `Send + 'static` bounds | **Zero-heap stackless state machines** built directly into the compiler (`poll_once` and `block_on`) |
| **Structured concurrency primitives** | Library threads and channels (`std::thread`, `mpsc`) | **First-class keywords** (`worker`, `spawn`, `send`, `receive`, `join`) on isolated OS-thread worker stacks + `core.channel` |
| **Day-to-day syntax** | Mandatory semicolons, explicit return types on every `fn`, no default or named arguments | **Semicolon-free newlines**, automatic `fun` return-type inference, default & named/reordered arguments, `.Ok`/`.Err`/`.Some`/`.None` dot-shorthand, `is` pattern predicates, `??` coalescing |
| **Project manifest security** | Full TOML | **Bounded YAML 1.2** (`<= 256 KiB`, no anchors/aliases/tags), `bounds_checks: false` disallowed, SHA-256 `falcon.lock` integrity verification |
| **All-in-one SDK** | `rustc` + `cargo` + separate `rustfmt` + separate `rust-analyzer` | **Single binary SDK** bundling compiler, formatter (`falcon fmt`), Language Server (`falcon lsp`), LTO/PGO tooling, and 53 stdlib modules |

> **Honest perspective:** Rust currently has a far larger third-party package ecosystem (`crates.io`) and mature installers across every OS. Falcon `0.1.0` focuses on delivering a cohesive, zero-GC, zero-heap, verification-enabled systems SDK (starting with Windows x64) where you spend far less time fighting memory ceremony and more time shipping verified native code.

---

## Key Features

- **Zero GC · Zero RC · Zero General-Purpose Heap:** Dynamic data lives on compiler-managed segmented data stacks (`1 MiB` primary, `256 KiB` temp, `64 KiB` per worker). No garbage collector pauses, no atomic reference-count traffic, no `malloc`/`free` overhead.
- **Automatic Escape-Safe Checkpointing:** The compiler analyzes value escapes across functions, loops, nested scopes, and sub-loop dead intervals and automatically inserts stack rewinds — no manual arena management required.
- **Zero-Ownership Mode + Strict Opt-In:** Write straightforward code with no `'a` lifetimes by default, or pass `--strict-ownership` to enable strict manual move/borrow diagnostics (`E1701`–`E1709`).
- **42 Implemented Keywords & Ergonomic Syntax:** Semicolon-free newlines, automatic `fun` return-type inference, default/named/reordered arguments, `struct`, `impl`, `trait`, generics & const generics, `enum` (unit, tuple, and struct variants), tuples, `match`, infix `is`, capturing/escaping closures, `.Ok`/`.Err`/`.Some`/`.None`, `let ... else`, `if let`, and `??`.
- **Static Type Effects (`![...]`):** Zero-runtime-cost effect tags (`pure`, `io`, `alloc`, `panic`, `async`, `unsafe`, `mut`, `no_alloc`) inferred automatically across calls, methods, closures, `static mut`, `extern "C"`, and trait/impl subeffecting.
- **Built-in Verification & SMT Export:** `requires`, `ensures` (with `result`), loop/standalone `invariant`, zero-wrapper refinement types, purity checking (`E0625`), built-in `QF_LIA` symbolic prover (`E0626` + zero-cost elision of proven checks), `--emit-smt` (`.smt2` export for Z3/CVC5), and `core.verify` (BFS model checker + property-based testing with automatic shrinking).
- **Zero-Heap Async & Isolated OS-Thread Workers:** Built-in stackless `async`/`await` state machines (`poll_once`, `block_on`) plus native OS-thread concurrency keywords (`worker`, `spawn`, `send`, `receive`, `join`) and `core.sync`/`core.channel`/`core.atomic`.
- **Low-Level & Bare-Metal Ready:** `#[repr(C)]`, `#[packed]`, `#[align(N)]`, `union`, raw pointers (`*T` inside `unsafe`), volatile MMIO (`core.ptr`), inline `asm!`, explicit SIMD (`core.simd`), and `--freestanding` / `--entry` / `--linker-script` builds.
- **Native LLVM Optimization Pipeline:** `-O0`–`-O4`/`-Os`/`-Oz`, `target_cpu` tuning (`native`, `x86-64`, `x86-64-v3`), ThinLTO (`--lto`), Full LTO (`--lto-full`), PGO (`--pgo-generate` / `pgo merge` / `--pgo-use`), SSO-23 inline strings, disjoint TBAA for `FlatArr<T>`, `noalias`/`readonly` parameter proofs, and bounds-check elimination.
- **Built-in Developer Tooling:** Mandatory `falcon.yaml` manifest, SHA-256 `falcon.lock`, definition-addressed `--incremental` caching, `falcon test`, `falcon fmt` (comment-preserving idempotent formatter), `falcon lsp` (diagnostics, hover, go-to-definition, completion, semantic tokens, formatting), `-g` debug info, `--asan`, `--ubsan`, and JSON diagnostics.
- **53 Standard Library Modules:** Covering types, collections, text, math, SIMD, I/O, filesystem, networking/HTTP, OS processes, time/datetime, atomics/sync/workers, testing, logging, and formal verification.

---

## How Falcon Works

### Compilation Pipeline

```mermaid
flowchart LR
    Src["Source (.fc) + falcon.yaml"] --> Manifest["Manifest & Lock<br/>Validation"]
    Src --> Parse["Lexing, Parsing &<br/>Async/Worker Lowering"]
    Manifest --> Check["Type Checking, Effect<br/>Inference & Symbolic Prover"]
    Parse --> Check
    Check --> IR["Typed Intermediate Form &<br/>Monomorphization"]
    IR --> Mem["Zero-Ownership, Escape<br/>Analysis & Safety Checks"]
    Mem --> Opt["Auto-Checkpoints, TBAA,<br/>BCE & LLVM IR"]
    Opt --> Link["LLVM Optimizer<br/>-O0..-O4 / LTO / PGO"]
    Link --> Bin["Native Executable<br/>(Zero GC / Zero Heap)"]
```

### 1. Compiler-Managed Segmented Data Stacks
Instead of calling `malloc`/`free` or running a tracing GC, Falcon allocates dynamic values (strings, `FlatArr<T>`, `MapI64`, `SetI64`, `Pool<T>`, etc.) on segmented data stacks:
- **Primary Data Stack:** `1 MiB` (grows by segments when needed)
- **Temporary Stack:** `256 KiB`
- **Isolated Worker Stacks:** `64 KiB` per worker (up to `32` concurrent worker slots, bounded `16`-entry FIFO message queues)

When a scope or loop iteration ends, Falcon rewinds the stack pointer in **O(1)** — freeing every temporary allocation from that region in a single pointer update with zero fragmentation and zero destructor storms.

### 2. Static Placement Tiers (0–3)
Every value's placement is chosen statically at compile time:
- **Tier 0 (OS stack / registers):** scalars, small structs, eligible fixed arrays.
- **Tier 1 (Direct caller-slot return):** large return values written directly into the caller's slot without copying.
- **Tier 2 (Zero-flag rewind & bounded scratch):** single-entry/exit checkpoints without branch flags, plus alias-checked bounded string scratch buffers (`<= 256 B`).
- **Tier 3 (Combined bump stack):** large locals sharing a single bounds-checked bump allocation per frame.

### 3. Automatic Escape-Safe Checkpointing
Falcon's escape analysis inspects every function frame, loop, nested lexical scope, and sub-loop dead interval. Whenever a temporary allocation cannot escape through a return slot, outer write, `&mut` reference, raw pointer, cast, or dereference write, the compiler automatically inserts a checkpoint and rewind:
- Helper calls returning strings or arrays reclaim automatically on return.
- Temporary dynamic arrays inside loops rewind on every iteration (including `continue`, `break`, and `return`).
- Mixed loops reclaim temporary strings every iteration while an outer top-of-stack `FlatArr<T>` extends **in place (`O(1)`, zero copy)**.

### 4. Zero-Ownership Transforms (Default Mode)
To eliminate `'a` lifetime annotations and borrow-checker friction without sacrificing soundness, default builds automatically apply:
- Auto-copy on reuse of copyable values
- Alias-safe snapshotting when references overlap across calls
- Escape promotion of referenced locals into the caller's region (tracking structs, enums, tuples, arrays, and interprocedural calls)

Want strict manual move/borrow checking instead? Pass `--strict-ownership`.

### 5. Minimal Runtime & Freestanding Mode
Compiled programs link a tiny GC-free, heap-free native runtime (`261` ABI symbols, zero general-purpose allocator calls, prebuilt for fast linking and ThinLTO). For kernels, bootloaders, and embedded targets, pass `--freestanding` to omit the runtime and host CRT completely (bounds/contract/assert failures trap cleanly via `@llvm.trap()`).

---

## Installation & Setup (`.exe` Installer)

### System Requirements
- **OS:** Windows 10 or Windows 11 (64-bit, `x64`)
- **Native Linking Toolchain:**
  - **LLVM `clang`** in `PATH` or `C:\Program Files\LLVM\bin` (`lld-link` and `llvm-profdata` for LTO/PGO)
  - **Microsoft Visual C++ Build Tools / Windows SDK** (for native MSVC linking & CRT libraries; open *x64 Native Tools Command Prompt* or run `vcvars64.bat` if linking from a plain terminal)

### Option A — Windows Setup Installer (`.exe`)
1. Download the latest `falcon-0.1.0-x86_64-windows-setup.exe` from this repository's **Releases** page.
2. Run the `.exe` installer and select your install directory (default: `%LOCALAPPDATA%\Programs\Falcon`).
3. Keep **"Add Falcon to user PATH"** enabled (adds `<InstallDir>\bin` to your user `PATH` and sets `FALCON_HOME`).
4. Keep **"Install Falcon extension for VS Code / Antigravity / Cursor / VSCodium"** enabled if you want automatic syntax highlighting and `falcon lsp` integration.
5. Open a **new** terminal and verify:

```bat
falcon --version
falcon --help
falcon stdlib list
falcon runtime info
```

### Option B — Portable Archive (`.zip`)
1. Extract the portable `.zip` archive (if provided in Releases) to a folder like `C:\Falcon`.
2. Add `C:\Falcon\bin` to your user `PATH` and set `FALCON_HOME=C:\Falcon`.
3. Open a new terminal and run `falcon --version`.

### Verify Download Checksums (PowerShell)
```powershell
Get-FileHash falcon-0.1.0-x86_64-windows-setup.exe -Algorithm SHA256
```
Compare the hash against `SHA256SUMS.txt` attached to the release.

### Uninstall
- **Installer (`.exe`):** Open **Settings → Apps → Installed apps** and uninstall **Falcon SDK 0.1.0**, or run `"%LOCALAPPDATA%\Programs\Falcon\unins000.exe"` (removes SDK files, Start Menu shortcuts, `PATH` entry, and `FALCON_HOME`).
- **Portable (`.zip`):** Remove `<ExtractDir>\bin` from `PATH`, delete `FALCON_HOME`, and delete the extracted folder.

---

## Quick Start

```bat
falcon new hello
cd hello
falcon run
```

Generated project layout:

```text
hello/
  falcon.yaml     # Mandatory project manifest
  src/
    main.fc       # Entry source file
  .gitignore
```

Build an optimized native executable with ThinLTO:

```bat
falcon build --release --lto -o hello.exe
hello.exe
```

Run the included examples (after cloning/downloading this repo):

```bat
falcon run examples\01_hello
falcon run examples\05_auto_memory --release
falcon check examples\09_verification_effects --emit-smt
```

---

## Language at a Glance

```fc
import core.io

type Month = u8 where self >= 1 && self <= 12

fun clamp_month(m: Month, offset: i64 = 0) ![pure, no_alloc]
    ensures result >= 1 && result <= 12
{
    let next = (m as i64) + offset
    return if next < 1 { 1 } else if next > 12 { 12 } else { next }
}

fun find_even(a: i64, b: i64) {
    if a % 2 == 0 { return .Some(a) }
    if b % 2 == 0 { return .Some(b) }
    return .None
}

async fun compute(x: i32) {
    await async_yield()
    return x + 10
}

fun main() {
    let m: Month = 6
    let factor: i64 = 2
    let scale = |v: i64| v * factor

    let picked = find_even(7, 14) ?? -1
    let async_val = block_on(compute(32))

    println("month={clamp_month(m, offset: 3)} picked={picked} scaled={scale(picked)} async={async_val}")
}
```

---

## Complete Language Reference

### Summary

| Item | Count |
|---|---:|
| Reserved keywords | **42** (all 42 implemented) |
| Operators | **39** |
| Primitive types | **18** |
| Standard library modules (`core.*`) | **53** (10 categories) |
| Minimal runtime ABI symbols | **261** (0 heap allocator calls) |

### Keywords (42)

| Category | Keyword | Status | Notes |
|---|---|---|---|
| **Declarations (5)** | `fun` | Implemented | Function declaration (`fun name(a: i32) { ... }`). Legacy `-> Type` on `fun` definitions is rejected (`E1104`); bodyless `trait` method declarations specify `-> Type`. |
| | `let` | Implemented | Immutable local binding by default. Also supports `let <pat> = expr else { ... }`. |
| | `mut` | Implemented | Mutable binding / mutable reference (`let mut x`, `&mut T`). |
| | `const` | Implemented | Compile-time constant (`const N: i64 = 10`) and const generics. |
| | `static` | Implemented | Static item (`static` / `static mut`). |
| **Types & Abstraction (5)** | `struct` | Implemented | Product type with named fields. |
| | `enum` | Implemented | Tagged union (unit, tuple, and struct variants). |
| | `trait` | Implemented | Trait declarations with signatures and default methods. |
| | `impl` | Implemented | Inherent and trait implementations (`impl T`, `impl Trait for T`). |
| | `type` | Implemented | Type alias (`type Pair<T> = (T, T)`) and refinement types (`type Month = u8 where self >= 1 && self <= 12`). |
| **Modules & Visibility (3)** | `pub` | Implemented | Public visibility (private by default). |
| | `mod` | Implemented | Module declaration (`mod math { ... }`). |
| | `import` | Implemented | Module/item import (`import core.io`, `import math_helpers`, `import pkg::{A, B as C}`). |
| **Control Flow (10)** | `return` | Implemented | Return from function (`main()` allows implicit `return 0`). |
| | `if` | Implemented | Conditional branch, expression, and `if let` pattern binding. |
| | `else` | Implemented | Alternative branch (`else`, `else if`, `let ... else`). |
| | `match` | Implemented | Exhaustive pattern matching expression (`=>`). |
| | `loop` | Implemented | Infinite loop (`break` to exit). |
| | `while` | Implemented | Condition loop. |
| | `for` | Implemented | Range and iterator loop (`for i in 0..n`, `for i in 0..=n`, `for x in slice`). |
| | `in` | Implemented | Used with `for`. |
| | `break` | Implemented | Exit enclosing loop. |
| | `continue` | Implemented | Skip to next loop iteration. |
| **Literals, Casts & Bounds (5)** | `true` | Implemented | Boolean literal. |
| | `false` | Implemented | Boolean literal. |
| | `as` | Implemented | Explicit cast (`x as f64`, `&mut x as *u32`) and import alias. |
| | `is` | Implemented | Infix pattern predicate (`opt is Option::Some(_)`, `n is 1..=10`, `x is 1 \| 2`). |
| | `where` | Implemented | Generic constraints and refinement predicates. |
| **Contracts, Safety & FFI (7)** | `requires` | Implemented | Precondition checked statically and at entry (exit `104`). |
| | `ensures` | Implemented | Postcondition with `result` checked statically and on every return path (exit `104`). |
| | `invariant` | Implemented | Loop (`while`/`loop`/`for`) and standalone invariant (exit `104`). |
| | `assert` | Implemented | Constant-checked when static; runtime assertion otherwise (exit `103`). |
| | `assume` | Partial | Feeds trusted hypotheses into the symbolic prover (emits unverified note in codegen). |
| | `unsafe` | Implemented | Unsafe block (`unsafe { ... }`). |
| | `extern` | Implemented | Foreign function block (`extern "C" { ... }`). |
| **Async & Concurrency (7)** | `async` | Implemented | `async fun` zero-heap stackless state machine. |
| | `await` | Implemented | Prefix `await expr` and postfix `expr.await`. |
| | `worker` | Implemented | `worker fun name(id: i32, arg: i64)` isolated OS-thread worker. |
| | `spawn` | Implemented | Starts an OS-thread worker and returns its `i32` handle. |
| | `send` | Implemented | Enqueues an `i64` message to a worker's input queue. |
| | `receive` | Implemented | Dequeues an `i64` message from a worker's output queue. |
| | `join` | Implemented | Waits for a worker to finish and returns its `i32` exit code. |

### Operators (39) & Delimiters

| Category | Operators |
|---|---|
| Arithmetic (5) | `+`, `-`, `*`, `/`, `%` |
| Comparison (6) | `==`, `!=`, `<`, `>`, `<=`, `>=` |
| Logical (3) | `&&`, `\|\|`, `!` |
| Bitwise (6) | `&`, `\|`, `^`, `~`, `<<`, `>>` |
| Assignment & Compound (11) | `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `\|=`, `^=`, `<<=`, `>>=` |
| Paths, Arrows & Misc (8) | `->`, `=>`, `::`, `.`, `..`, `..=`, `?`, `??` |

**Delimiters:** `(`, `)`, `{`, `}`, `[`, `]`, `,`, `;`, `:`, `@`, `#`  
**Literals:** integers (`42`, `0xFF`, `0b1010`, `0o755`), floats (`3.14`, `1e5`), strings (`"hello"`), chars (`'a'`), format strings (`"val={x:.2}"`).

### Types & Primitives (18)

| Group | Types |
|---|---|
| Signed integers | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` |
| Unsigned integers | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` |
| Floating point | `f32`, `f64` |
| Other scalars | `bool`, `char`, `void` (unit `()`) |
| String | `str` / `String` (inline SSO-23 or data stack) |

**Compound & pointer types:** fixed arrays `[T; N]`, slices `[T]`, tuples `(T, U)` (`.0`/`.1` indexing & mutation), `&T`, `&mut T` (zero lifetime annotations), raw pointers `*T` (null-guarded inside `unsafe`), function types `fun(i32) -> bool`, generics & const generics (`FlatArr<T>`, `Buffer<T, const N: usize>`), and refinement types (`type Month = u8 where self >= 1 && self <= 12`).

### Core Language Features

- **Semicolon-Free Syntax:** Newlines terminate statements (`;` is optional unless putting multiple statements on one line).
- **Return-Type Inference, Default & Named Arguments:** `fun weighted_sum(a: i64, b: i64 = 5, c: i64 = 100) { return a + b + c }` — call as `weighted_sum(2, c: 200)` or `weighted_sum(c: 10, a: 3, b: 7)` with zero runtime cost.
- **Closures:** Non-capturing, capturing, and escaping/returned closures compile to zero-GC fat pointers `{ fn_ptr, env_ptr }`.
- **Structs, Traits, Enums & Pattern Matching:** `struct`, `impl`, `trait`, `impl Trait for T`, `enum` (unit, tuple, and struct variants), exhaustive `match` (ranges `1..=9`, OR patterns `|`, wildcards `_`), and infix `is` predicates.
- **`Option` & `Result` Ergonomics:** Dot-shorthand (`.Ok`, `.Err`, `.Some`, `.None`), `let ... else`, `if let`, and `??` fallback chaining.
- **Format Strings:** `print`, `println`, and `eprintln` support `str`, `bool`, all integers, `f32`, `f64`, precision (`{x:.2}`), hex (`{x:x}`), and binary (`{x:b}`).
- **Built-in Containers:** Fixed arrays `[T; N]`, slices `[T]`, tuples `(T, U)`, `FixedBuf8`, `DynArr<T>` (pointer-stable chunked array), `FlatArr<T>` (contiguous SIMD-friendly dynamic array), `Stack<T>`, `Queue<T>`, `MapI64`, `SetI64`, `Pool<T>` (generational arena with 8-byte `Handle`), and `RelArena<T>`.

### Static Type Effects (`![...]`)

Optional zero-runtime-overhead annotations on functions, traits, impl methods, and `extern "C"` declarations:
- **Tags:** `pure`, `io`, `alloc`, `panic`, `async`, `unsafe`, `mut`, `no_alloc`.
- **Automatic inference:** Unannotated functions infer effects automatically via fixed-point propagation over calls, methods, closures, `static mut`, and trait/impl subeffecting. Local `mut` variables stay `pure`.
- **Diagnostics:** `E0622` (unknown effect), `E0623` (conflicting effects like `![pure, io]` or `![alloc, no_alloc]`), `E0624` (effect violation pointing at the offending site).

### Built-in Verification, Contracts & Refinements

- **Contracts:** `requires` (checked on entry), `ensures` (binds `result`, checked on every return), loop (`while`/`loop`/`for`) and standalone `invariant`. Contract failures exit with **`104`**; `assert` failures exit with **`103`** (`@llvm.trap()` under `--freestanding`).
- **Refinement types:** `type Month = u8 where self >= 1 && self <= 12` — zero wrapper struct overhead.
- **Static checks:** Purity check (`E0625`: contracts/refinements may not perform `io`, `unsafe`, `async`, or `mut`), built-in `QF_LIA` symbolic interval/affine/difference-closure prover (`E0626` on provably false predicates; proven-true checks are elided at zero runtime cost).
- **SMT-LIB2 export:** `falcon check --emit-smt [out.smt2]` outputs standalone `QF_LIA` obligations compatible with Z3 and CVC5.
- **Model & property checking (`core.verify`):** `verify_state_machine` (exhaustive zero-GC BFS explorer), `verify_bounded_steps`, `prop_check_i64`, and `prop_check_pair_i64` (deterministic sampling with shrinking). Reusable helpers live in `core.contracts`.

### Stackless Async / Await

```fc
async fun add_after_yield(x: i32) {
    await async_yield()
    return x + 10
}
```
Supports prefix `await expr`, postfix `expr.await`, step-by-step `poll_once(&mut fut)` (`Poll::Pending` / `Poll::Ready(v)`), and `block_on(fut)` — compiled to zero-heap state machines.

### OS-Thread Concurrency & Sync

- **Worker keywords:** `worker fun`, `spawn`, `send`, `receive`, `join` run on isolated OS threads with dedicated `64 KiB` worker stacks and bounded `16`-entry FIFO queues (up to `32` workers).
- **Synchronization library:** `core.atomic`, `core.mutex`, `core.rwlock`, `core.condvar`, `core.channel` (bounded MPMC ring buffers), and `core.sync` (`Once`, `Barrier`, `WaitGroup`).

### Low-Level Systems & Bare-Metal

- **Layout & untagged unions:** `#[repr(C)]`, `#[packed]` / `#[repr(packed)]`, `#[align(N)]` / `#[repr(align(N))]`, `union`.
- **Pointers, MMIO & asm:** `*A as *B`, `&T`/`&mut T as *T`, `*T as usize`, `int as *T`, volatile MMIO (`volatile_read_*` / `volatile_write_*` in `core.ptr`), inline `asm!` inside `unsafe { ... }`.
- **Explicit SIMD (`core.simd`):** `simd_f32x4_*`, `simd_f64x2_*`, `simd_i32x4_*` lowered directly to LLVM vector IR.
- **Freestanding:** `--freestanding`, `--entry <symbol>`, `--linker-script <path>`.

---

## Standard Library (`core.*`, 53 Modules)

Flat imports (`import core.<module>`) across 10 categories:

| Category | Count | Modules |
|---|---:|---|
| `types` | 7 | `primitives`, `option`, `result`, `tuple`, `convert`, `comparison`, `error` |
| `collections` | 7 | `array`, `slice`, `collections`, `iter`, `algo`, `pool`, `relref` |
| `text` | 5 | `string`, `char`, `unicode`, `strconv`, `fmt` |
| `math` | 5 | `math`, `numeric`, `rand`, `hash`, `simd` |
| `io` | 6 | `io`, `fs`, `path`, `bytes`, `buffer`, `serialize` |
| `sys` | 4 | `sys`, `args`, `process`, `ptr` |
| `time` | 2 | `time`, `datetime` |
| `net` | 5 | `net`, `dns`, `tcp`, `udp`, `http` |
| `sync` | 7 | `atomic`, `mutex`, `rwlock`, `condvar`, `channel`, `sync`, `worker` |
| `testing` | 5 | `assert`, `contracts`, `test`, `log`, `verify` |

---

## Project Manifest (`falcon.yaml`)

Every project command (`check`, `build`, `run`, `test`, `clean`, `metadata`, `deps`) requires a valid `falcon.yaml` (discovered upward from the current directory, or explicitly via `--manifest <path>`). Commands that work without a manifest: `new`, `init`, `fmt`, `lsp`, `--version`, `--help`, `stdlib list`, `runtime info`, `runtime build-bc`, and `pgo merge`.

```yaml
package:
  name: "my_app"           # ^[A-Za-z][A-Za-z0-9_-]{0,63}$
  version: "0.1.0"         # strict SemVer MAJOR.MINOR.PATCH
  edition: "2026"          # "2024" | "2025" | "2026"

entry: "src/main.fc"       # relative .fc path inside project root

build:
  opt_level: "O0"          # O0..O4, Os, Oz (--release uses O3)
  release: false
  lto: "none"              # bool or "none" | "thin" | "full"
  pgo_profile: "pgo.profdata" # optional merged PGO profile
  bitcode_runtime: false
  freestanding: false
  target_cpu: "native"     # e.g. "native", "x86-64", "x86-64-v3"
  features: []             # optional CPU feature flags
  output: "app.exe"        # optional safe relative path
  emit_llvm: false
  emit_obj: false
  incremental: false

target: "native"

compiler:
  strict_ownership: false
  bounds_checks: true      # safety invariant: `false` is rejected (E2405)
  stdlib: true

dependencies: {}
  # mathutil:
  #   version: "^1.0.0"
  #   path: "deps/mathutil"
  #   checksum: "<sha256>"
```

- **Bounded safe YAML 1.2:** Max `256 KiB`, nesting `<= 32`, nodes `<= 16,384`; rejects tabs, anchors (`&`), aliases (`*`), merge keys (`<<`), custom tags, multi-doc streams, block scalars, and duplicate keys.
- **Reproducible `falcon.lock`:** `falcon deps resolve` writes a deterministic lockfile with SHA-256 package digests; `falcon deps verify` rejects tampering (`E2412`).
- **Manifest diagnostics:** `E2401` (missing), `E2402` (malformed/unsafe YAML), `E2403`–`E2406` (schema/types/duplicate keys/`bounds_checks: false`), `E2407`–`E2409` (entry/name/path-traversal), `E2410`–`E2413` (SemVer/cycles/conflicts/SHA-256/lockfile).

---

## CLI Reference

| Command | Description |
|---|---|
| `falcon new <name>` | Create a new project (`falcon.yaml`, `src/main.fc`, `.gitignore`) |
| `falcon init [dir]` | Add a valid `falcon.yaml` to an existing directory |
| `falcon check [path]` | Type-check, verify contracts/effects, optionally `--emit-smt [out.smt2]` or `--incremental` |
| `falcon build [path]` | Compile native executable (`-o`, `--release`, `-O0`..`-O4`/`-Os`/`-Oz`, `--lto`, `--lto-full`, `--pgo-generate`, `--pgo-use`, `--target-cpu`, `--features`, `--freestanding`, `--strict-ownership`, `-g`, `--asan`, `--ubsan`, `--emit-llvm`, `--emit-obj`, `--incremental`) |
| `falcon run [path]` | Compile and execute a project |
| `falcon test [dir]` | Build and run project tests (`tests/*.fc`, `src/*_test.fc`) |
| `falcon manifest validate [path]` | Parse and validate `falcon.yaml` |
| `falcon metadata [path]` | Inspect resolved manifest metadata (`--format text\|json`) |
| `falcon deps <subcmd>` | Manage dependencies and `falcon.lock` (`list`, `resolve`, `verify`, `add`) |
| `falcon clean [dir]` | Remove build cache artifacts |
| `falcon fmt [paths...]` | Format `.fc` files (comment-preserving, idempotent; `--check`, `--stdout`) |
| `falcon lsp` | Start Language Server Protocol server over stdio (diagnostics, hover, go-to-definition, completion, semantic tokens, formatting) |
| `falcon stdlib list` | List all 53 `core.*` standard library modules |
| `falcon runtime info` | Inspect runtime memory model and all 261 ABI symbols |
| `falcon runtime build-bc` | Prebuild ThinLTO bitcode (`.bc`) and object runtime bundle |
| `falcon pgo merge <dir> -o <out.profdata>` | Merge `.profraw` profiles for PGO |

**Global flags:** `--color=<auto|always|never>`, `--diagnostic-format=<human|json>`, `-q`/`--quiet`, `-v`/`--verbose`, `-h`/`--help`, `-V`/`--version`.

---

## Examples (10 Runnable Projects)

Ten standalone runnable projects showing how to use every major Falcon feature (each has its own `falcon.yaml`):

| # | Example | Highlights | Command |
|---|---|---|---|
| 01 | [`01_hello`](examples/01_hello/) | Minimal project layout, `falcon.yaml`, `println` | `falcon run examples/01_hello` |
| 02 | [`02_basics`](examples/02_basics/) | Semicolon-free syntax, multi-file local modules, inference, defaults & named args, loops, capturing closures, format specifiers | `falcon run examples/02_basics` |
| 03 | [`03_structs_enums_match`](examples/03_structs_enums_match/) | `struct`, `impl`, `trait`/`impl Trait for T`, `enum` (unit/tuple/struct variants), tuples, `match` ranges & OR patterns, `is` predicate | `falcon run examples/03_structs_enums_match` |
| 04 | [`04_collections_algo`](examples/04_collections_algo/) | Zero-GC `FlatArr<T>`, `MapI64`, `SetI64`, generational `Pool<T>` + `Handle`, `StringBuilder`, FNV-1a hashing, sort & binary search | `falcon run examples/04_collections_algo --release` |
| 05 | [`05_auto_memory`](examples/05_auto_memory/) | Automatic escape-safe checkpointing verified live (`rt_stack_used()`, `rt_heap_alloc_count() == 0`) | `falcon run examples/05_auto_memory --release` |
| 06 | [`06_error_handling`](examples/06_error_handling/) | `.Ok`/`.Err`/`.Some`/`.None` dot-shorthand, `let ... else`, `if let`, `??` coalescing chains, `core.strconv`, `assert`, `eprintln` | `falcon run examples/06_error_handling` |
| 07 | [`07_async_await`](examples/07_async_await/) | Zero-heap stackless `async fun`, `await`/`.await`, `async_yield`, `poll_once`, `block_on` | `falcon run examples/07_async_await --release` |
| 08 | [`08_systems_lowlevel`](examples/08_systems_lowlevel/) | `#[repr(C)]`, `union`, raw pointers, volatile MMIO (`core.ptr`), explicit SIMD (`core.simd`), `core.math`, `core.sys`, `Instant` | `falcon run examples/08_systems_lowlevel --release` |
| 09 | [`09_verification_effects`](examples/09_verification_effects/) | Static effects (`![pure, no_alloc]`), `requires`/`ensures`/`invariant`, refinement types, `core.contracts`, `core.verify` BFS model checker & shrinking | `falcon run examples/09_verification_effects` |
| 10 | [`10_concurrency_workers`](examples/10_concurrency_workers/) | Isolated OS-thread `worker fun`/`spawn`/`send`/`receive`/`join` and bounded MPMC `core.channel` | `falcon run examples/10_concurrency_workers` |

See [examples/README.md](examples/README.md) for extra formatting and `--emit-smt` commands.

---

## Current Limitations

- **External SMT solver:** Verification includes a built-in `QF_LIA` symbolic prover, refinement types, purity/disproof diagnostics (`E0625`/`E0626`), runtime checks, `core.verify`, and `--emit-smt` export for Z3/CVC5; no external SMT solver is bundled inside the installer binary.
- **External C callbacks:** Falcon closures (including capturing/escaping closures, `core.test`, and `core.worker`) work via zero-GC fat pointers `{ fn_ptr, env_ptr }`. Arbitrary third-party C library callbacks without `user_data` require non-capturing functions.
- **Non-top-of-stack growing buffers:** Top-of-stack `FlatArr<T>` buffers extend in place (`O(1)`, zero copy). Older slabs with newer persistent allocations above them stay bump-allocated until an enclosing scope rewinds to remain alias-safe without a GC.
- **TLS / HTTPS:** `core.http` supports strict bounded HTTP/1.1 client and server operations; HTTPS/TLS is not yet built in.
- **Platform installers:** Windows x64 (`.exe` setup installer) is packaged and tested in `0.1.0`; Linux and macOS installers are planned for future releases.

---

## License

Copyright © 2026 Falcon Language Contributors. All rights reserved.

Falcon SDK is distributed as a **proprietary binary SDK** under the [Falcon SDK Binary License Agreement](LICENSE):

- **Allowed:** Free to install and use the SDK for personal, educational, or commercial development, and to distribute/sell executables compiled from your own Falcon programs without royalty.
- **Not allowed:** Redistributing, reselling, modifying, or reverse engineering the Falcon SDK installer or compiler binaries without written permission.
- **Source code:** The Falcon compiler source code is proprietary and is **not** open-sourced under this license.
- **Third-party tools:** Host-installed linking tools (LLVM `clang`, MSVC Build Tools / Windows SDK, platform linkers) remain under their own licenses.
