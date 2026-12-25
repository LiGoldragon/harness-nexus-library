# Harness Nexus library upgrades

## 1.2.0 — new Ethos, for Flow turnover

The shared events and state use Response, Failure, Tokens, Compaction, EndReason
and Flow where the previous name wrapped the same type. Positions and payloads
are unchanged. Update subscribers with the Harness Nexus. This version takes
FlowId from the new Flow's ordinary Signal; it does not define a second type.
