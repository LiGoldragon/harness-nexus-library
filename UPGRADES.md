# Upgrades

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
