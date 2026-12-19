//! A session's state, moved by each event its transcript tells, as vision
//! harness-nexus 1.2.0 draws it. The work a session has in flight is kept by
//! its Nexus beside the state, and given here to be moved with it.

use crate::{Event, Flow, State, WorkId};

impl State {
    /// The state after one event, the work in flight moved with it. A
    /// context size moves no state: its tokens are the Nexus's to keep.
    pub fn after(&self, event: &Event, in_flight: &mut Vec<WorkId>) -> State {
        match event {
            Event::PromptSubmitted | Event::ToolUsed => State::Flowing(Flow::Working),
            Event::PermissionAsked => State::Flowing(Flow::Blocked),
            Event::WorkStarted(work) => {
                in_flight.push(work.clone());
                self.clone()
            }
            Event::WorkEnded(work) => {
                in_flight.retain(|held| held != work);
                match self {
                    State::Flowing(Flow::Waiting) if in_flight.is_empty() => {
                        State::Flowing(Flow::Rested)
                    }
                    _ => self.clone(),
                }
            }
            Event::TurnEnded | Event::Interrupted | Event::Failed(_) => {
                State::Flowing(if in_flight.is_empty() {
                    Flow::Rested
                } else {
                    Flow::Waiting
                })
            }
            Event::ContextSize(_) => self.clone(),
        }
    }

    /// The state once its harness goes down: a flowing session rests, and
    /// its work in flight went down with it.
    pub fn down(&self, in_flight: &mut Vec<WorkId>) -> State {
        in_flight.clear();
        match self {
            State::Flowing(_) => State::Flowing(Flow::Rested),
            _ => self.clone(),
        }
    }

    /// A session a HarnessReset may act on now: Rested, or Dry.
    pub fn resettable(&self) -> bool {
        matches!(self, State::Dry | State::Flowing(Flow::Rested))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Failure, Tokens};

    fn work(id: &str) -> WorkId {
        WorkId(id.to_string())
    }

    #[test]
    fn a_dry_session_works_once_a_prompt_is_submitted() {
        let mut in_flight = Vec::new();
        assert_eq!(
            State::Dry.after(&Event::PromptSubmitted, &mut in_flight),
            State::Flowing(Flow::Working)
        );
    }

    #[test]
    fn a_turn_that_ends_rests_or_waits_on_its_work_in_flight() {
        let working = State::Flowing(Flow::Working);
        let mut in_flight = Vec::new();
        for ending in [
            Event::TurnEnded,
            Event::Interrupted,
            Event::Failed(Failure("x".into())),
        ] {
            assert_eq!(
                working.after(&ending, &mut in_flight),
                State::Flowing(Flow::Rested)
            );
        }
        let started = working.after(&Event::WorkStarted(work("b1")), &mut in_flight);
        assert_eq!(started, working);
        let waiting = started.after(&Event::TurnEnded, &mut in_flight);
        assert_eq!(waiting, State::Flowing(Flow::Waiting));
        assert_eq!(
            waiting.after(&Event::PromptSubmitted, &mut in_flight.clone()),
            State::Flowing(Flow::Working)
        );
        assert_eq!(
            waiting.after(&Event::WorkEnded(work("b1")), &mut in_flight),
            State::Flowing(Flow::Rested)
        );
        assert!(in_flight.is_empty());
    }

    #[test]
    fn a_waiting_session_rests_only_when_the_last_work_ends() {
        let mut in_flight = vec![work("b1"), work("b2")];
        let waiting = State::Flowing(Flow::Waiting);
        let after_one = waiting.after(&Event::WorkEnded(work("b1")), &mut in_flight);
        assert_eq!(after_one, waiting);
        assert_eq!(
            after_one.after(&Event::WorkEnded(work("b2")), &mut in_flight),
            State::Flowing(Flow::Rested)
        );
    }

    #[test]
    fn a_blocked_session_works_again_when_the_permission_is_given() {
        let mut in_flight = Vec::new();
        let blocked = State::Flowing(Flow::Working).after(&Event::PermissionAsked, &mut in_flight);
        assert_eq!(blocked, State::Flowing(Flow::Blocked));
        assert_eq!(
            blocked.after(&Event::ToolUsed, &mut in_flight),
            State::Flowing(Flow::Working)
        );
    }

    #[test]
    fn a_context_size_moves_no_state() {
        let mut in_flight = Vec::new();
        assert_eq!(
            State::Dry.after(&Event::ContextSize(Tokens(10)), &mut in_flight),
            State::Dry
        );
    }

    #[test]
    fn a_harness_that_goes_down_rests_its_session_and_drops_its_work() {
        for flow in [Flow::Working, Flow::Waiting, Flow::Blocked, Flow::Rested] {
            let mut in_flight = vec![work("b1")];
            assert_eq!(
                State::Flowing(flow).down(&mut in_flight),
                State::Flowing(Flow::Rested)
            );
            assert!(in_flight.is_empty());
        }
        assert_eq!(State::Dry.down(&mut Vec::new()), State::Dry);
    }

    #[test]
    fn only_a_rested_or_dry_session_is_reset_at_once() {
        assert!(State::Dry.resettable());
        assert!(State::Flowing(Flow::Rested).resettable());
        assert!(!State::Flowing(Flow::Working).resettable());
        assert!(!State::Flowing(Flow::Waiting).resettable());
    }
}
