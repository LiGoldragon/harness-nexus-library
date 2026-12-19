# Upgrades

## 1.1.0 — repinned onto Signal 18.0.0 and Ethos Zero 52.0.1

The library is regenerated at ethos-zero 52.0.1 (`ffd49c2`, branch
`notion-emission-digest`) and pinned to signal 18.0.0 (`1ba7c85`, branch
`notion-emission-digest`). The targets of the same repin are nexus 0.18.0
(`b066d9d`) and translator 0.14.1 (`e4daca9`); the library depends on neither.
`protos` (`e1d7e96`) and `datom-codec` (`f95ddde`) stay: they are the revisions
signal 18.0.0 pins. Minor, because the generated types' digests move.

- **Breaking, in Rust:** `harness::DIGEST` (the one per-file digest constant)
  is removed. Every generated type now bears `impl ::signal::Contracted`, with
  `CONTRACT_DIGEST`, its own digest: SessionId, Launch, Transcripts, Offset,
  Tokens, WorkId, Failure, Flow, State and Event. A consumer reads a type's
  digest as `<T as Contracted>::CONTRACT_DIGEST`. Nothing else in the public
  API changes: no type, field, variant or function moves.
- The library declares no Signal (no Input and Output), so it greets with
  nothing and bears no `Greeting`. The greeting before and after is none; the
  Harness Nexuses and the Capsule compose the library's types into their own.
- The digests moved. Before, the library had one digest, `DIGEST`,
  7376014205569874905 (composed from 1861066941032211751). Now each type has
  its own:

  | Type | CONTRACT_DIGEST |
  |---|---|
  | SessionId | -9154846321249113460 |
  | Launch | -99793074930723073 |
  | Transcripts | -7154083562954304585 |
  | Offset | 6592688932838847813 |
  | Tokens | -824084122067484533 |
  | WorkId | 2793678505284175053 |
  | Failure | 3538001639233317661 |
  | Flow | 2986043160544498751 |
  | State | 2976899874827488927 |
  | Event | 8754113369357059875 |

- `signal` was already a direct dependency (it supplies `ContractDigest` and
  `Handshake` to the generated code), so only its pin moved. The flake's
  ethos-zero input and its generated check are at `ffd49c2`.
- The Matrix format and the state transitions are unchanged.

## 1.0.2 — Blocked ends a turn as Working does

`State::after` follows the state diagram of vision harness-nexus 1.3.0. A turn
that ends while Blocked ends as one that ends while Working: TurnEnded,
Interrupted and Failed move Blocked to Rested with nothing in flight, and to
Waiting with work in flight. Interrupted while Waiting leaves it Waiting: no
turn runs and its work is still in flight. Every other edge is as in 1.0.1.

The Ethos (`ethos/library.ethos`) and the generated code are unchanged, so
nothing on the wire moves. The Matrix format stays, so there is no upgrade of
an old file on open: the greeting before and after is the same.

## 1.0.1 — the transitions follow the diagram strictly

`State::after` follows the state diagram of vision harness-nexus 1.2.0 and no
looser: a state with no edge for an event stays as it is, and Ended takes in
every event. PromptSubmitted moves only Dry, Rested and Waiting to Working;
TurnEnded, Interrupted and Failed move only Working; PermissionAsked moves
only Working to Blocked; ToolUsed moves only Blocked to Working; the last
WorkEnded moves only Waiting to Rested. Before, Ended could come back to life,
Dry could be moved by TurnEnded, ToolUsed or PermissionAsked, and Rested by
PermissionAsked.

- The tests moved to the repository harness-nexus-library-tests.
- The flake's fmt check covers every source file by name found, not two.
- The ethos-zero configuration of the generated check is the committed file
  `checks/configuration/nexus/ethos-zero.datom`.

## 1.0.0 — the rewrite

The library is rewritten from vision harness-nexus 1.2.0: its types are
declared in `ethos/library.ethos` and generated whole into `src/generated`, and
how a state moves on each event is written by hand in `src/transition.rs`.
