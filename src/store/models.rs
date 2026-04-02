//! Domain model types and status enums.
//!
//! Defines `Project`, `Task`, `Session`, `Subtask`, and their associated
//! status/mode enums with serialization and display support.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub repo_path: String,
    pub default_branch: String,
    pub created_at: String,
    pub is_git_linked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Draft,
    Pending,
    Working,
    Interrupted,
    InReview,
    Conflict,
    CiFailed,
    Done,
    Error,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Pending => "pending",
            Self::Working => "working",
            Self::Interrupted => "interrupted",
            Self::InReview => "in_review",
            Self::Conflict => "conflict",
            Self::CiFailed => "ci_failed",
            Self::Done => "done",
            Self::Error => "error",
        }
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Draft => "✎",
            Self::Pending => "☐",
            Self::Working => "●",
            Self::Interrupted => "◌",
            Self::InReview => "◐",
            Self::Conflict => "⚠",
            Self::CiFailed => "⊘",
            Self::Done => "✓",
            Self::Error => "✗",
        }
    }

    /// Returns whether transitioning from `self` to `new_status` is a valid state change.
    ///
    /// Valid transitions:
    /// ```text
    /// Draft       → Pending
    /// Pending     → Working, Draft
    /// Working     → InReview, Interrupted, Error, Pending, Done
    /// Interrupted → Working, Pending, Done
    /// InReview    → Done, Working, Conflict, CiFailed, Pending
    /// Conflict    → InReview, Working, Pending, Done, CiFailed
    /// CiFailed    → InReview, Working, Pending, Done, Conflict
    /// Done        → (terminal)
    /// Error       → Pending
    /// ```
    pub fn can_transition_to(self, new_status: Self) -> bool {
        if self == new_status {
            return true;
        }
        matches!(
            (self, new_status),
            (Self::Draft | Self::Error, Self::Pending)
                | (Self::Pending, Self::Working | Self::Draft)
                | (
                    Self::Working,
                    Self::InReview | Self::Interrupted | Self::Error | Self::Pending | Self::Done
                )
                | (
                    Self::Interrupted,
                    Self::Working | Self::Pending | Self::Done
                )
                | (
                    Self::InReview,
                    Self::Done | Self::Working | Self::Conflict | Self::CiFailed | Self::Pending
                )
                | (
                    Self::Conflict | Self::CiFailed,
                    Self::InReview
                        | Self::Working
                        | Self::Pending
                        | Self::Done
                        | Self::Conflict
                        | Self::CiFailed
                )
        )
    }

    /// Sort priority for the task queue panel display.
    /// Lower values appear first: `in_review` → `ci_failed` → `conflict` → `interrupted` → `error` → `pending` → `working` → `done`.
    pub fn sort_priority(&self) -> u8 {
        match self {
            Self::Draft => 0,
            Self::InReview => 1,
            Self::CiFailed => 2,
            Self::Conflict => 3,
            Self::Interrupted => 4,
            Self::Error => 5,
            Self::Pending => 6,
            Self::Working => 7,
            Self::Done => 8,
        }
    }
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaskStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "draft" => Ok(Self::Draft),
            "pending" => Ok(Self::Pending),
            "working" | "in_progress" => Ok(Self::Working),
            "interrupted" => Ok(Self::Interrupted),
            "in_review" => Ok(Self::InReview),
            "conflict" => Ok(Self::Conflict),
            "ci_failed" => Ok(Self::CiFailed),
            "done" => Ok(Self::Done),
            "error" => Ok(Self::Error),
            _ => Err(format!("unknown task status: {s}")),
        }
    }
}

/// Per-status task counts for the project sidebar.
#[derive(Debug, Clone, Default)]
pub struct TaskStatusCounts {
    pub draft: usize,
    pub pending: usize,
    pub working: usize,
    pub interrupted: usize,
    pub in_review: usize,
    pub conflict: usize,
    pub ci_failed: usize,
    pub error: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskMode {
    Autonomous,
    Supervised,
    Exploration,
}

impl TaskMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Autonomous => "autonomous",
            Self::Supervised => "supervised",
            Self::Exploration => "exploration",
        }
    }
}

impl fmt::Display for TaskMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaskMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "autonomous" => Ok(Self::Autonomous),
            "supervised" => Ok(Self::Supervised),
            "exploration" => Ok(Self::Exploration),
            _ => Err(format!("unknown task mode: {s}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PushMode {
    Pr,
    Push,
}

impl PushMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pr => "pr",
            Self::Push => "push",
        }
    }
}

impl fmt::Display for PushMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for PushMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pr" => Ok(Self::Pr),
            "push" => Ok(Self::Push),
            _ => Err(format!("unknown push mode: {s}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CiStatus {
    Running,
    Passed,
    Failed,
}

impl CiStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Passed => "passed",
            Self::Failed => "failed",
        }
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Running => "⟳",
            Self::Passed => "✓",
            Self::Failed => "✗",
        }
    }
}

impl fmt::Display for CiStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CiStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "running" => Ok(Self::Running),
            "passed" => Ok(Self::Passed),
            "failed" => Ok(Self::Failed),
            _ => Err(format!("unknown CI status: {s}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    ChangesRequested,
}

impl ApprovalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::ChangesRequested => "changes_requested",
        }
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Pending => "○",
            Self::Approved => "✓",
            Self::ChangesRequested => "△",
        }
    }
}

impl fmt::Display for ApprovalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ApprovalStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "changes_requested" => Ok(Self::ChangesRequested),
            _ => Err(format!("unknown approval status: {s}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub mode: TaskMode,
    pub session_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub sort_order: i64,
    pub pr_url: Option<String>,
    pub branch: Option<String>,
    pub base: Option<String>,
    pub push_mode: PushMode,
    pub ci_status: Option<CiStatus>,
    pub review_loop: bool,
    pub is_draft: bool,
    pub approval_status: Option<ApprovalStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subtask {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub description: String,
    pub status: TaskStatus,
    pub sort_order: i64,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeProgressItem {
    pub subject: String,
    pub status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaudeStatus {
    Idle,
    Working,
    Interrupted,
    Done,
    Error,
}

impl ClaudeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Working => "working",
            Self::Interrupted => "interrupted",
            Self::Done => "done",
            Self::Error => "error",
        }
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Idle => "○",
            Self::Working => "●",
            Self::Interrupted => "◌",
            Self::Done => "✓",
            Self::Error => "✗",
        }
    }
}

impl fmt::Display for ClaudeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ClaudeStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "idle" => Ok(Self::Idle),
            "working" => Ok(Self::Working),
            "interrupted" => Ok(Self::Interrupted),
            "done" => Ok(Self::Done),
            "error" => Ok(Self::Error),
            _ => Err(format!("unknown claude status: {s}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub project_id: String,
    pub branch_name: String,
    pub worktree_path: String,
    pub tab_label: String,
    pub claude_status: ClaudeStatus,
    pub status_message: String,
    pub last_activity_at: String,
    pub files_changed: i64,
    pub lines_added: i64,
    pub lines_removed: i64,
    pub created_at: String,
    pub closed_at: Option<String>,
    pub claude_progress: Vec<ClaudeProgressItem>,
    pub claude_session_id: Option<String>,
}

/// Tracks rate limit state. DB-backed fields are loaded from the `rate_limit_state` table.
/// `reset_5h` and `reset_7d` are populated from the API cache at runtime, not stored in DB.
#[derive(Debug, Clone, Default)]
pub struct RateLimitState {
    pub is_rate_limited: bool,
    pub limit_type: Option<String>,
    pub rate_limited_at: Option<String>,
    pub reset_at: Option<String>,
    pub usage_5h_pct: Option<f64>,
    pub usage_7d_pct: Option<f64>,
    /// Time until 5h window resets (e.g. "2h30m"), from API
    pub reset_5h: Option<String>,
    /// Time until 7d window resets (e.g. "3d12h"), from API
    pub reset_7d: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalSession {
    pub id: String,
    pub project_path: String,
    pub project_name: String,
    pub model: Option<String>,
    pub git_branch: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub last_scanned_at: String,
    pub jsonl_path: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_status_round_trip() {
        for status in [
            TaskStatus::Draft,
            TaskStatus::Pending,
            TaskStatus::Working,
            TaskStatus::Interrupted,
            TaskStatus::InReview,
            TaskStatus::Conflict,
            TaskStatus::CiFailed,
            TaskStatus::Done,
            TaskStatus::Error,
        ] {
            assert_eq!(status.as_str().parse::<TaskStatus>().unwrap(), status);
            assert_eq!(status.to_string(), status.as_str());
        }
    }

    #[test]
    fn task_status_unknown_returns_error() {
        assert!("nonsense".parse::<TaskStatus>().is_err());
        assert!("".parse::<TaskStatus>().is_err());
    }

    #[test]
    fn task_status_symbols() {
        assert_eq!(TaskStatus::Draft.symbol(), "\u{270e}");
        assert_eq!(TaskStatus::Pending.symbol(), "\u{2610}");
        assert_eq!(TaskStatus::Working.symbol(), "\u{25cf}");
        assert_eq!(TaskStatus::Interrupted.symbol(), "\u{25cc}");
        assert_eq!(TaskStatus::InReview.symbol(), "\u{25d0}");
        assert_eq!(TaskStatus::Conflict.symbol(), "\u{26a0}");
        assert_eq!(TaskStatus::CiFailed.symbol(), "\u{2298}");
        assert_eq!(TaskStatus::Done.symbol(), "\u{2713}");
        assert_eq!(TaskStatus::Error.symbol(), "\u{2717}");
    }

    #[test]
    fn task_mode_round_trip() {
        for mode in [
            TaskMode::Autonomous,
            TaskMode::Supervised,
            TaskMode::Exploration,
        ] {
            assert_eq!(mode.as_str().parse::<TaskMode>().unwrap(), mode);
            assert_eq!(mode.to_string(), mode.as_str());
        }
    }

    #[test]
    fn task_mode_unknown_returns_error() {
        assert!("nonsense".parse::<TaskMode>().is_err());
        assert!("".parse::<TaskMode>().is_err());
    }

    #[test]
    fn push_mode_round_trip() {
        for mode in [PushMode::Pr, PushMode::Push] {
            assert_eq!(mode.as_str().parse::<PushMode>().unwrap(), mode);
            assert_eq!(mode.to_string(), mode.as_str());
        }
    }

    #[test]
    fn push_mode_unknown_returns_error() {
        assert!("nonsense".parse::<PushMode>().is_err());
        assert!("".parse::<PushMode>().is_err());
    }

    #[test]
    fn claude_status_round_trip() {
        for status in [
            ClaudeStatus::Idle,
            ClaudeStatus::Working,
            ClaudeStatus::Interrupted,
            ClaudeStatus::Done,
            ClaudeStatus::Error,
        ] {
            assert_eq!(status.as_str().parse::<ClaudeStatus>().unwrap(), status);
            assert_eq!(status.to_string(), status.as_str());
        }
    }

    #[test]
    fn claude_status_unknown_returns_error() {
        assert!("nonsense".parse::<ClaudeStatus>().is_err());
        assert!("".parse::<ClaudeStatus>().is_err());
    }

    #[test]
    fn claude_status_symbols() {
        assert_eq!(ClaudeStatus::Idle.symbol(), "\u{25cb}");
        assert_eq!(ClaudeStatus::Working.symbol(), "\u{25cf}");
        assert_eq!(ClaudeStatus::Interrupted.symbol(), "\u{25cc}");
        assert_eq!(ClaudeStatus::Done.symbol(), "\u{2713}");
        assert_eq!(ClaudeStatus::Error.symbol(), "\u{2717}");
    }

    #[test]
    fn ci_status_round_trip() {
        for status in [CiStatus::Running, CiStatus::Passed, CiStatus::Failed] {
            assert_eq!(status.as_str().parse::<CiStatus>().unwrap(), status);
            assert_eq!(status.to_string(), status.as_str());
        }
    }

    #[test]
    fn ci_status_unknown_returns_error() {
        assert!("nonsense".parse::<CiStatus>().is_err());
        assert!("".parse::<CiStatus>().is_err());
    }

    #[test]
    fn task_status_sort_priority_ordering() {
        assert_eq!(TaskStatus::Draft.sort_priority(), 0);
        assert_eq!(TaskStatus::InReview.sort_priority(), 1);
        assert_eq!(TaskStatus::CiFailed.sort_priority(), 2);
        assert_eq!(TaskStatus::Conflict.sort_priority(), 3);
        assert_eq!(TaskStatus::Interrupted.sort_priority(), 4);
        assert_eq!(TaskStatus::Error.sort_priority(), 5);
        assert_eq!(TaskStatus::Pending.sort_priority(), 6);
        assert_eq!(TaskStatus::Working.sort_priority(), 7);
        assert_eq!(TaskStatus::Done.sort_priority(), 8);

        // Verify ordering: Draft < InReview < ... < Done
        assert!(TaskStatus::Draft.sort_priority() < TaskStatus::Pending.sort_priority());
        assert!(TaskStatus::Working.sort_priority() < TaskStatus::Done.sort_priority());
    }

    #[test]
    fn task_status_valid_transitions() {
        // Draft → Pending
        assert!(TaskStatus::Draft.can_transition_to(TaskStatus::Pending));
        // Pending → Working
        assert!(TaskStatus::Pending.can_transition_to(TaskStatus::Working));
        // Working → InReview, Interrupted, Error, Pending, Done
        assert!(TaskStatus::Working.can_transition_to(TaskStatus::InReview));
        assert!(TaskStatus::Working.can_transition_to(TaskStatus::Interrupted));
        assert!(TaskStatus::Working.can_transition_to(TaskStatus::Error));
        assert!(TaskStatus::Working.can_transition_to(TaskStatus::Pending));
        assert!(TaskStatus::Working.can_transition_to(TaskStatus::Done));
        // InReview → Done, Working, Conflict, CiFailed, Pending
        assert!(TaskStatus::InReview.can_transition_to(TaskStatus::Done));
        assert!(TaskStatus::InReview.can_transition_to(TaskStatus::Working));
        assert!(TaskStatus::InReview.can_transition_to(TaskStatus::Conflict));
        assert!(TaskStatus::InReview.can_transition_to(TaskStatus::CiFailed));
        assert!(TaskStatus::InReview.can_transition_to(TaskStatus::Pending));
        // Interrupted → Working, Pending, Done
        assert!(TaskStatus::Interrupted.can_transition_to(TaskStatus::Working));
        assert!(TaskStatus::Interrupted.can_transition_to(TaskStatus::Pending));
        assert!(TaskStatus::Interrupted.can_transition_to(TaskStatus::Done));
        // Conflict/CiFailed → InReview, Working, Pending, Done
        assert!(TaskStatus::Conflict.can_transition_to(TaskStatus::InReview));
        assert!(TaskStatus::CiFailed.can_transition_to(TaskStatus::InReview));
        assert!(TaskStatus::Conflict.can_transition_to(TaskStatus::Working));
        assert!(TaskStatus::CiFailed.can_transition_to(TaskStatus::Pending));
        assert!(TaskStatus::Conflict.can_transition_to(TaskStatus::Done));
        assert!(TaskStatus::CiFailed.can_transition_to(TaskStatus::Done));
        // Error → Pending
        assert!(TaskStatus::Error.can_transition_to(TaskStatus::Pending));
        // Self-transitions are valid
        assert!(TaskStatus::Working.can_transition_to(TaskStatus::Working));
    }

    #[test]
    fn task_status_invalid_transitions() {
        // Done is terminal
        assert!(!TaskStatus::Done.can_transition_to(TaskStatus::Pending));
        assert!(!TaskStatus::Done.can_transition_to(TaskStatus::Working));
        // Draft can only go to Pending
        assert!(!TaskStatus::Draft.can_transition_to(TaskStatus::Working));
        assert!(!TaskStatus::Draft.can_transition_to(TaskStatus::Done));
        // Pending can't go directly to InReview or Done
        assert!(!TaskStatus::Pending.can_transition_to(TaskStatus::InReview));
        assert!(!TaskStatus::Pending.can_transition_to(TaskStatus::Done));
        // Error can't go directly to Working
        assert!(!TaskStatus::Error.can_transition_to(TaskStatus::Working));
    }

    #[test]
    fn task_status_conflict_ci_failed_cross_transitions() {
        // Conflict ↔ CiFailed
        assert!(TaskStatus::Conflict.can_transition_to(TaskStatus::CiFailed));
        assert!(TaskStatus::CiFailed.can_transition_to(TaskStatus::Conflict));
        // Both can go to Working and Done
        assert!(TaskStatus::Conflict.can_transition_to(TaskStatus::Working));
        assert!(TaskStatus::CiFailed.can_transition_to(TaskStatus::Working));
        assert!(TaskStatus::Conflict.can_transition_to(TaskStatus::Done));
        assert!(TaskStatus::CiFailed.can_transition_to(TaskStatus::Done));
    }

    #[test]
    fn task_status_done_is_terminal_for_all() {
        let all_statuses = [
            TaskStatus::Draft,
            TaskStatus::Pending,
            TaskStatus::Working,
            TaskStatus::Interrupted,
            TaskStatus::InReview,
            TaskStatus::Conflict,
            TaskStatus::CiFailed,
            TaskStatus::Error,
        ];
        for status in all_statuses {
            assert!(
                !TaskStatus::Done.can_transition_to(status),
                "Done should not transition to {status}"
            );
        }
    }

    #[test]
    fn task_status_self_transitions_always_valid() {
        let all_statuses = [
            TaskStatus::Draft,
            TaskStatus::Pending,
            TaskStatus::Working,
            TaskStatus::Interrupted,
            TaskStatus::InReview,
            TaskStatus::Conflict,
            TaskStatus::CiFailed,
            TaskStatus::Done,
            TaskStatus::Error,
        ];
        for status in all_statuses {
            assert!(
                status.can_transition_to(status),
                "{status} should self-transition"
            );
        }
    }

    #[test]
    fn task_status_in_progress_alias_parses() {
        // "in_progress" is a legacy alias for Working
        let status: TaskStatus = "in_progress".parse().unwrap();
        assert_eq!(status, TaskStatus::Working);
    }

    #[test]
    fn ci_status_symbols() {
        assert_eq!(CiStatus::Running.symbol(), "\u{27f3}");
        assert_eq!(CiStatus::Passed.symbol(), "\u{2713}");
        assert_eq!(CiStatus::Failed.symbol(), "\u{2717}");
    }

    #[test]
    fn approval_status_round_trip() {
        for status in [
            ApprovalStatus::Pending,
            ApprovalStatus::Approved,
            ApprovalStatus::ChangesRequested,
        ] {
            assert_eq!(status.as_str().parse::<ApprovalStatus>().unwrap(), status);
            assert_eq!(status.to_string(), status.as_str());
        }
    }

    #[test]
    fn approval_status_unknown_returns_error() {
        assert!("nonsense".parse::<ApprovalStatus>().is_err());
        assert!("".parse::<ApprovalStatus>().is_err());
    }

    #[test]
    fn approval_status_symbols() {
        assert_eq!(ApprovalStatus::Pending.symbol(), "\u{25cb}");
        assert_eq!(ApprovalStatus::Approved.symbol(), "\u{2713}");
        assert_eq!(ApprovalStatus::ChangesRequested.symbol(), "\u{25b3}");
    }

    #[test]
    fn task_status_counts_default_is_all_zero() {
        let counts = TaskStatusCounts::default();
        assert_eq!(counts.draft, 0);
        assert_eq!(counts.pending, 0);
        assert_eq!(counts.working, 0);
        assert_eq!(counts.interrupted, 0);
        assert_eq!(counts.in_review, 0);
        assert_eq!(counts.conflict, 0);
        assert_eq!(counts.ci_failed, 0);
        assert_eq!(counts.error, 0);
    }

    #[test]
    fn task_status_sort_priority_is_unique_per_status() {
        let all = [
            TaskStatus::Draft,
            TaskStatus::InReview,
            TaskStatus::CiFailed,
            TaskStatus::Conflict,
            TaskStatus::Interrupted,
            TaskStatus::Error,
            TaskStatus::Pending,
            TaskStatus::Working,
            TaskStatus::Done,
        ];
        let mut priorities: Vec<u8> = all.iter().map(TaskStatus::sort_priority).collect();
        priorities.sort_unstable();
        priorities.dedup();
        assert_eq!(
            priorities.len(),
            all.len(),
            "each status must have a unique sort priority"
        );
    }
}
