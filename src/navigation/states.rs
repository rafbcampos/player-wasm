//! Navigation state type definitions

/// Navigation state type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateType {
    /// View state displays a view
    View,
    /// Action state evaluates an expression
    Action,
    /// Async action state can await async operations
    AsyncAction,
    /// External state delegates to host
    External,
    /// Flow state enters a nested flow
    Flow,
    /// End state terminates the flow
    End,
}

impl StateType {
    /// Get string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::View => "VIEW",
            Self::Action => "ACTION",
            Self::AsyncAction => "ASYNC_ACTION",
            Self::External => "EXTERNAL",
            Self::Flow => "FLOW",
            Self::End => "END",
        }
    }
}

impl std::fmt::Display for StateType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
