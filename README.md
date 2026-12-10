<div align="center">

<img width="100%" alt="header" src="https://capsule-render.vercel.app/api?type=waving&height=210&text=QMS%20Faucet%20Bot&fontAlign=50&fontAlignY=36&fontSize=56&desc=Argon2d%20PoW%20Mining%20and%20Auto%20Claim%20for%20QMS%20Faucet&descAlign=50&descAlignY=58"/>

<img alt="typing" src="https://readme-typing-svg.demolab.com?font=Inter&size=18&duration=3000&pause=650&center=true&vCenter=true&width=900&lines=Wallet+Address+Login+%7C+No+Private+Key+Needed;Argon2d+Proof+of+Work+%7C+CPU+or+CUDA+GPU;Captcha+Solver+%7C+Auto+Claim+at+Target;Multi+Wallet+%7C+Proxy+Support"/>

<p>
  <img alt="rust" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white"/>
  <img alt="platform" src="https://img.shields.io/badge/Platform-QMS%20Faucet-111111"/>
  <img alt="gpu" src="https://img.shields.io/badge/GPU-CUDA%20Optional-111111"/>
  <img alt="proxy" src="https://img.shields.io/badge/Proxy-Supported-111111"/>
  <img alt="author" src="https://img.shields.io/badge/by-Yuurisandesu-111111"/>
</p>

<p>
  <b>QMS Faucet Bot</b> is a multi-wallet mining automation client for the QMS Faucet.<br/>
  It reads wallet addresses from <code>address.txt</code>, no private key needed, opens a mining session through a captcha solver, mines Argon2d proof of work on the CPU or on a CUDA GPU when one is available, and claims the reward once the target balance is reached, then sleeps until the next cycle, all across multiple wallets with proxy support.<br/>
  Built and distributed by <b>Yuurisandesu</b>.
</p>

</div>

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Configuration](#configuration)
- [GPU Acceleration](#gpu-acceleration)
- [Running the Bot](#running-the-bot)
- [Run Modes](#run-modes)
- [Features](#features)
- [File Structure](#file-structure)
- [Disclaimer](#disclaimer)

---

## Requirements

- Git
- A supported platform: Linux x86_64, Windows x86_64, or macOS Apple Silicon

No compiler or runtime is needed to run the prebuilt binary. Building from source needs a full Rust toolchain.

---

## Installation

**Clone the repository:**

```bash
git clone https://github.com/Yuurisan-N1/Qms-Faucet.git
cd Qms-Faucet
```

**Download the binary for your platform from the latest release:**

https://github.com/Yuurisan-N1/Qms-Faucet/releases/latest

| File | Platform | Link |
|---|---|---|
| `qms-faucet-bot-linux-x86_64` | Linux x86_64 | [Download](https://github.com/Yuurisan-N1/Qms-Faucet/releases/latest/download/qms-faucet-bot-linux-x86_64) |
| `qms-faucet-bot-macos-aarch64` | macOS Apple Silicon | [Download](https://github.com/Yuurisan-N1/Qms-Faucet/releases/latest/download/qms-faucet-bot-macos-aarch64) |
| `qms-faucet-bot-windows-x86_64.exe` | Windows x86_64 | [Download](https://github.com/Yuurisan-N1/Qms-Faucet/releases/latest/download/qms-faucet-bot-windows-x86_64.exe) |

Place the downloaded binary in the same folder as `address.txt`, `proxy.txt`, and `config.json`.

**Linux / macOS, mark executable:**

```bash
chmod +x qms-faucet-bot-linux-x86_64
```

---

## Configuration

### 1. Wallet Addresses (address.txt)

Fill `address.txt` with one wallet address per line. Only the public address is needed, never a private key. Blank lines and lines starting with `#` are ignored:

```
0xabc1234567890abcdef1234567890abcdef1234
0xdef4567890abcdef1234567890abcdef1234567
```

### 2. Proxy (proxy.txt)

Fill `proxy.txt` with proxies, one per line (optional, leave empty to connect directly):

```
http://user:pass@host:port
socks5://user:pass@host:port
```

Proxies are paired to wallets by index. A repeated proxy line across several wallets is detected and noted in the log, since it means those wallets share one IP.

### 3. Bot Settings (config.json)

```json
{
  "settings": {
    "sleep_seconds": 3600,
    "target_qms": 10.0
  }
}
```

| Key | Default | Description |
|---|---|---|
| `sleep_seconds` | `3600` | Seconds the bot waits between cycles |
| `target_qms` | `10.0` | QMS balance target before a claim is made. If set below the faucet's own minimum claim, the faucet minimum is used instead |

### 4. Solver (solver/solver.yaml)

`solver/solver.yaml` holds the Turnstile solver endpoint used to open each mining session. The default URL is already set:

```yaml
solver:
  url: https://solver.yuurisan.my.id
```

---

## GPU Acceleration

The bot mines on the CPU by default and automatically switches to a CUDA GPU when one passes a short self test at startup. No flag is needed, detection is automatic.

Building the GPU kernel from source requires the NVIDIA CUDA Toolkit (`nvcc`) installed separately; this step is optional and only needed if a prebuilt binary without GPU support is used:

```bash
./scripts/build_cuda.sh
```

The script detects the installed CUDA version and the GPU's compute capability automatically. If `nvcc` is not found, it prints a message and exits; the bot still runs fine on the CPU without this step.

Force CPU-only mining even when a GPU is present:

```bash
QMS_FORCE_CPU=1 ./qms-faucet-bot-linux-x86_64
```

If the GPU fails its self test at startup, the bot logs the reason and falls back to the CPU automatically without stopping.

---

## Running the Bot

Make `run.sh` executable first (Linux / macOS):

```bash
chmod +x run.sh
```

Then choose a mode:

```bash
./run.sh direct   # build if needed and run in foreground (default)
./run.sh nohup    # build if needed and run in background, logs to qms-faucet-bot.log
./run.sh screen   # build if needed and run in a detached screen session
./run.sh tmux     # build if needed and run in a detached tmux session
./run.sh logs     # tail the log file
./run.sh stop     # kill the running bot process
```

For background mode, tail the log anytime:

```bash
tail -f qms-faucet-bot.log
```

For screen mode, attach anytime:

```bash
screen -r qms-faucet-bot
```

Press `Ctrl+C` once to stop the bot cleanly when running in foreground; the active mining sessions are closed before the process exits. Pressing it a second time forces an immediate stop.

### Manual run with a specific mode

```bash
# Linux / macOS
./target/release/qms-faucet-bot loop

# Windows
.\target\release\qms-faucet-bot.exe loop
```

---

## Run Modes

| Mode | Command | Description |
|---|---|---|
| loop | `qms-faucet-bot loop` | Repeating cycles across all wallets, mine then claim, sleep between cycles (default) |
| once | `qms-faucet-bot once` | A single cycle across all wallets, then exit |
| mine | `qms-faucet-bot mine` | Mine only, one pass across all wallets, no claim |
| claim | `qms-faucet-bot claim` | Open a session and claim only, no mining |
| probe | `qms-faucet-bot probe` | Check connectivity and report the detected mining backend |
| selftest | `qms-faucet-bot selftest` | Offline checks, no network |

---

## Features

### Wallet Address Login
Each wallet in `address.txt` is validated as a proper address before use. No private key, password, or signature is ever required, only the public address.

### Argon2d Proof of Work
The bot mines the faucet's Argon2d challenge using the exact parameters the faucet reports for each session: cost, memory, parallelism, and difficulty. A native CPU implementation is always available.

### CUDA GPU Acceleration
When a CUDA-capable GPU is present and passes a short self test, mining runs on the GPU instead of the CPU for substantially higher hashrate. Detection and fallback are automatic and require no configuration.

### Captcha Solver
Every mining session is opened through a Turnstile captcha solved automatically via the endpoint in `solver/solver.yaml`.

### Auto Claim at Target
The bot mines until the wallet's balance reaches the configured target, or the faucet's own minimum claim amount if the target is set too low, then claims automatically.

### Stale Session Recovery
If a wallet already has a mining session open from a previous run, the bot detects and releases it before starting a fresh one, so an interrupted run never leaves a wallet stuck.

### Session Retry
A session that fails to open because the faucet is busy or at its concurrency limit is retried automatically before the wallet is skipped for that cycle.

### Multi Wallet
All wallets in `address.txt` are processed within every cycle. Each wallet uses its own proxy slot from `proxy.txt` and reports its own mined shares and claimed balance.

### Proxy Support
Proxies are loaded from `proxy.txt` and paired to wallets by position. Running without proxies is fully supported.

### Auto Countdown
After all wallets complete a cycle the bot shows a live countdown until the next cycle starts.

---

## File Structure

```text
Qms-Faucet/
├── .github/
│   └── workflows/
│       └── build.yml                    # CI (not triggered, two gitignored source files break the build)
├── assets/
│   └── icon.ico                         # Windows binary icon
├── cuda/
│   ├── arch/
│   │   ├── default.cuh                  # Fallback CUDA architecture flags
│   │   ├── sm_75.cuh                    # Turing architecture flags
│   │   ├── sm_86.cuh                    # Ampere architecture flags
│   │   ├── sm_89.cuh                    # Ada Lovelace architecture flags
│   │   └── sm_90.cuh                    # Hopper architecture flags
│   ├── include/
│   │   ├── qms_cuda.h                   # Public C header for the CUDA kernel
│   │   ├── qms_errors.h                 # CUDA error code definitions
│   │   └── qms_types.h                  # Shared CUDA type definitions
│   ├── kernels/
│   │   ├── argon2_blake2b.cuh           # Blake2b primitive used inside the Argon2d kernel
│   │   ├── argon2_kernel.cu             # Argon2d GPU kernel
│   │   └── common.cuh                   # Shared kernel helpers
│   └── tests/
│       ├── argon2d_ref.py               # Reference vector generator (gitignored)
│       ├── blake2b_check.cu             # Blake2b conformance test (gitignored)
│       ├── gpu_hash_check.c             # Host-side hash check tool (gitignored)
│       ├── gpu_parity.py                # CPU vs GPU parity checker (gitignored)
│       └── rfc_check.py                 # RFC 9106 Argon2 conformance check (gitignored)
├── downloader/
│   ├── utils/
│   │   └── banner.rb                    # Banner for the Ruby binary downloader
│   └── bot.rb                           # Standalone Ruby binary downloader (alternate distribution path)
├── scripts/
│   ├── build_cuda.sh                    # Detects nvcc and GPU arch, compiles the CUDA kernel
│   └── package.sh                       # Builds a clean distributable source archive
├── src/
│   ├── cuda/
│   │   ├── batch.rs                     # GPU batch nonce scheduler
│   │   ├── buffer.rs                    # Device memory buffer wrapper
│   │   ├── device.rs                    # CUDA device enumeration and selection
│   │   ├── error.rs                     # CUDA error types
│   │   ├── ffi.rs                       # Raw CUDA driver API bindings
│   │   ├── hash.rs                      # GPU hash result reader
│   │   ├── launch.rs                    # Kernel launch parameter builder
│   │   ├── loader.rs                    # Dynamic CUDA driver library loader
│   │   └── mod.rs
│   ├── domain/
│   │   ├── account.rs                   # Wallet address parser and validator
│   │   ├── faucet.rs                    # Faucet session, balance, and claim rule parser
│   │   ├── mod.rs
│   │   └── params.rs                    # Argon2d parameters and difficulty mask
│   ├── mine/
│   │   ├── argon2d.rs                   # Pure Rust Argon2d reference implementation (CPU path)
│   │   ├── backend.rs                   # CPU or GPU backend selector
│   │   ├── cpu.rs                       # Multi-threaded CPU miner
│   │   ├── gpu.rs                       # CUDA GPU miner
│   │   ├── hw.rs                        # Hardware probe, GPU self test, CPU fallback
│   │   ├── mod.rs
│   │   └── worker.rs                    # Nonce hashing worker loop
│   ├── modes/
│   │   ├── claim_only.rs                # Claim mode: open session and claim only
│   │   ├── mine_only.rs                 # Mine mode: mine only, one pass, no claim
│   │   ├── mod.rs
│   │   ├── probe.rs                     # Probe mode: connectivity and backend report
│   │   ├── run_loop.rs                  # Loop mode: repeating cycles with sleep between them
│   │   ├── run_once.rs                  # Once mode: a single cycle then exit
│   │   └── selftest.rs                  # Offline self-test checks
│   ├── net/
│   │   ├── client.rs                    # HTTP client builder with per-wallet proxy
│   │   ├── egress.rs                    # Proxy loader, picker, and duplicate detector
│   │   ├── gate.rs                      # Solver gateway client (distributed separately)
│   │   ├── mod.rs
│   │   ├── retry.rs                     # Request retry helper
│   │   ├── rpc.rs                       # Faucet RPC request builder
│   │   └── session.rs                   # Mining session lifecycle: open, heartbeat, close
│   ├── ops/
│   │   ├── bootstrap.rs                 # Startup: load wallets, proxies, faucet config
│   │   ├── captcha.rs                   # Turnstile solve via the solver gateway
│   │   ├── claim.rs                     # Claim request and reward parser
│   │   ├── mining.rs                    # Session start, share submission, mining loop
│   │   ├── mod.rs
│   │   └── pipeline.rs                  # Per-wallet pipeline: mine then claim, cycle report
│   ├── support/
│   │   ├── banner.rs                    # ASCII banner and terminal title
│   │   ├── cfg.rs                       # Config loader and schema
│   │   ├── clock.rs                     # Time helpers
│   │   ├── consts.rs                    # Base URL, solver keys, retry constants (distributed separately)
│   │   ├── error.rs                     # Error types and result alias
│   │   ├── log.rs                       # Colored log helpers, countdown, live hashrate line
│   │   ├── mod.rs
│   │   └── shutdown.rs                  # Graceful Ctrl+C and SIGTERM handling
│   └── main.rs                          # Entry point, signal handlers, mode dispatch
├── solver/
│   └── solver.yaml                      # Turnstile solver endpoint URL
├── .gitignore
├── address.txt                          # Wallet addresses, one per line
├── build.rs                             # Build script: compiles the CUDA kernel and embeds the icon
├── Cargo.lock
├── Cargo.toml                           # Project manifest and dependencies
├── config.json                          # Sleep duration and target balance setting
├── LICENSE                              # License file
├── Makefile                             # make targets: build, release, run, start, clean, size
├── proxy.txt                            # Proxy list (optional)
├── README.md                            # This file
└── run.sh                               # Run helper: direct, nohup, screen, tmux, logs, stop
```

---

## Disclaimer

This tool is built for educational and technical exploration purposes. Use it wisely and at your own responsibility.

---

<div align="center">
<img width="100%" alt="footer" src="https://capsule-render.vercel.app/api?type=waving&height=120&section=footer"/>
</div>