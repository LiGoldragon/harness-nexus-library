//! A session's state, moved by each event its transcript tells, as vision
//! harness-nexus 1.3.0 draws it. The work a session has in flight is kept by
//! its Nexus beside the state, and given here to be moved with it.

use crate::{Event, Flow, State, WorkId};

impl State {
    /// The state after one event, as the diagram of vision harness-nexus
    /// 1.3.0 draws it: a state the diagram gives no edge for that event stays
    /// as it is, and Ended takes in every event. The work in flight moves
    /// with the events that start and end it, while the session is not
    /// Ended. A context size moves no state: its tokens are the Nexus's.
    pub fn after(&self, event: &Event, in_flight: &mut Vec<WorkId>) -> State {
        if *self == State::Ended {
            return State::Ended;
        }
        match event {
            Event::WorkStarted(work) => in_flight.push(work.clone()),
            Event::WorkEnded(work) => in_flight.retain(|held| held != work),
            _ => {}
        }
        match (self, event) {
            (State::Dry | State::Flowing(Flow::Rested | Flow::Waiting), Event::PromptSubmitted) => {
                State::Flowing(Flow::Working)
            }
            (
                State::Flowing(Flow::Working | Flow::Blocked),
                Event::TurnEnded | Event::Interrupted | Event::Failed(_),
            ) => State::Flowing(if in_flight.is_empty() {
                Flow::Rested
            } else {
                Flow::Waiting
            }),
            (State::Flowing(Flow::Waiting), Event::WorkEnded(_)) if in_flight.is_empty() => {
                State::Flowing(Flow::Rested)
            }
            (State::Flowing(Flow::Working), Event::PermissionAsked) => {
                State::Flowing(Flow::Blocked)
            }
            (State::Flowing(Flow::Blocked), Event::ToolUsed) => State::Flowing(Flow::Working),
            _ => self.clone(),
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
