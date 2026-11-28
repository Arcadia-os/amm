# Arcadia AMM & Compute Worker

Decentralized compute marketplace on Solana and execution worker runtime for **Arcadia OS**.

## Multi-Repo Architecture

| Repository | Role | Key Components |
| :--- | :--- | :--- |
| **`Arcadia-os/arcadia`** | Core OS, Hypervisor & ISO Build | `core/` (KVM, cgroups, XDP/GPU-direct, TEE), `vendor/agent-isolate/`, `arcadia-os-build/` |
| **`Arcadia-os/arcadia-cli`** | Node Daemon, Tauri Shell & Desktop | `src/` (node CLI), `panel-tauri/` (Tauri v2), `panel/` (web UI), `orchestrator-bridge/`, `packaging/live-build/` |
| **`Arcadia-os/amm`** | Compute Market & Worker | `arcadia_amm/` (Solana Anchor program), `arcadia-worker/` (KVM sandbox + ZK prover) |
| **`Arcadia-os/arcadia-console`** | Public Web Portal | React/Vite browser console for enclave and sandbox management |

## Repository Structure

- `arcadia_amm/` — Anchor smart contract (`programs/arcadia_amm`), deployment runbooks, and TypeScript tests
- `arcadia-worker/` — KVM sandbox runner and zero-knowledge execution prover (connects via `Arcadia-os/arcadia-cli/orchestrator-bridge`)

## Build Commands

- Build worker runtime: `cd arcadia-worker && cargo build`
- Build and test Anchor program: `cd arcadia_amm && anchor build && anchor test`
