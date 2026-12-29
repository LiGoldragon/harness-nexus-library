# Harness Nexus library upgrades

## 1.3.1 — Logos

The library declaration and its generation check move to Logos Zero 55.0.0.
The generated Rust and the composed Harness digest are unchanged from 1.3.0.

## 1.3.0 — Flow 1.10.5

The library takes `FlowId` and its Datom support from the ordinary
`signal-flow` contract of Flow 1.10.5. `FilePath` is unchanged, and
`SessionId::identify` still uses the first six characters of the session ID.
The Harness digest includes the imported Flow digest: update the Harness
Nexus, its contracts, and its clients and subscribers together. The live
Codex 0.7 pair and its clients keep their existing pins until a separate cut.

## 1.2.0 — new Ethos, for Flow turnover

The shared events and state use Response, Failure, Tokens, Compaction, EndReason
and Flow where the previous name wrapped the same type. Positions and payloads
are unchanged. Update subscribers with the Harness Nexus. This version takes
FlowId from the new Flow's ordinary Signal; it does not define a second type.
