use crate::{Event, Flow, Observed, State, Transitionable};

impl Transitionable for Observed {
    fn after(&mut self, input: Event) {
        match input {
            Event::Started => self.state = State::Dry,
            Event::Resumed => {
                self.state = State::Flowing(Flow::Rested);
                self.background_work_vector.clear();
            }
            Event::PromptSubmitted(prompt) => {
                self.prompt_option = Some(prompt);
                self.state = State::Flowing(Flow::Working);
            }
            Event::ToolUsed => {
                self.state = State::Flowing(Flow::Working);
            }
            Event::PermissionAsked => self.state = State::Flowing(Flow::Blocked),
            Event::InFlight(work) => self.background_work_vector = work,
            Event::WorkStarted(work) => self.background_work_vector.push(work),
            Event::WorkEnded(work_id) => {
                self.background_work_vector
                    .retain(|work| work.work_id != work_id);
                if self.state == State::Flowing(Flow::Waiting)
                    && self.background_work_vector.is_empty()
                {
                    self.state = State::Flowing(Flow::Rested);
                }
            }
            Event::TurnEnded | Event::Interrupted | Event::Failed(_) => {
                self.state = State::Flowing(if self.background_work_vector.is_empty() {
                    Flow::Rested
                } else {
                    Flow::Waiting
                });
            }
            Event::ContextSize(tokens) => self.tokens = tokens,
            Event::Ended(_) => self.state = State::Ended,
            Event::Responded(_) | Event::Compacted(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BackgroundWork, Description, Prompt, PromptId, SessionId, Sha256, Tokens, WorkId, WorkKind};

    fn observed(state: State, background_work_vector: Vec<BackgroundWork>) -> Observed {
        Observed {
            session_id: SessionId("01a1fc39-854c-7721-8339-0495bf476131".to_string()),
            state,
            tokens: Tokens(0),
            background_work_vector,
            prompt_option: None,
        }
    }

    fn shell_work() -> BackgroundWork {
        BackgroundWork {
            work_id: WorkId("b1".to_string()),
            work_kind: WorkKind::Shell,
            description: Description("sleep".to_string()),
        }
    }

    #[test]
    fn submitting_a_prompt_changes_the_state_with_the_native_session_kept() {
        let mut session = observed(State::Dry, Vec::new());
        let session_id = session.session_id.clone();
        let prompt = Prompt {
            prompt_id: PromptId("prompt-1".to_string()),
            sha256: Sha256("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string()),
        };
        session.after(Event::PromptSubmitted(prompt.clone()));
        assert_eq!(session.prompt_option, Some(prompt));
        assert_eq!(session.state, State::Flowing(Flow::Working));
        assert_eq!(session.session_id, session_id);
    }

    #[test]
    fn resumed_rests_a_dry_session() {
        let mut session = observed(State::Dry, Vec::new());
        session.after(Event::Resumed);
        assert_eq!(session.state, State::Flowing(Flow::Rested));
    }

    #[test]
    fn resumed_rests_a_working_session_and_clears_its_background_work() {
        let mut session = observed(State::Flowing(Flow::Waiting), vec![shell_work()]);
        session.after(Event::Resumed);
        assert_eq!(session.state, State::Flowing(Flow::Rested));
        assert!(session.background_work_vector.is_empty());
    }

    #[test]
    fn resumed_keeps_the_context_size() {
        let mut session = observed(State::Flowing(Flow::Working), Vec::new());
        session.after(Event::ContextSize(Tokens(181204)));
        session.after(Event::Resumed);
        assert_eq!(session.tokens, Tokens(181204));
    }
}
