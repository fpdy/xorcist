use std::sync::mpsc;
use std::thread;

use crate::error::XorcistError;
use crate::jj::fetch_graph_log;

use super::{App, DEFAULT_BATCH_SIZE, JobKind, JobResult, LOAD_MORE_THRESHOLD};

impl App {
    pub fn set_log_limit(&mut self, limit: Option<usize>) {
        self.log_limit = limit;
        self.has_more_entries = match limit {
            None => false,
            Some(n) => self.graph_log.commit_count() >= n,
        };
    }

    pub fn request_load_more_check(&mut self) {
        self.pending_load_more = true;
    }

    pub fn should_load_more(&self) -> bool {
        if !self.pending_load_more {
            return false;
        }
        if self.log_limit.is_none() || !self.has_more_entries || self.is_loading_more {
            return false;
        }

        let entries_from_end = self.commit_count().saturating_sub(self.selected);
        entries_from_end <= LOAD_MORE_THRESHOLD
    }

    pub fn start_loading(&mut self) {
        self.is_loading_more = true;
        self.pending_load_more = false;
    }

    pub fn load_more_entries(&mut self) -> Result<bool, XorcistError> {
        let current_limit = self.log_limit.unwrap_or(DEFAULT_BATCH_SIZE);
        let requested_limit = current_limit.saturating_add(DEFAULT_BATCH_SIZE);
        let previous_selection = self.selected_change_id().map(str::to_string);
        let runner = self.runner();

        let (tx, rx) = mpsc::channel();
        if !self.start_job(JobKind::LoadMore, rx) {
            self.is_loading_more = false;
            return Ok(false);
        }

        thread::spawn(move || {
            let _ = tx.send(JobResult::LoadMore {
                previous_selection,
                requested_limit,
                result: fetch_graph_log(&*runner, Some(requested_limit)),
            });
        });
        Ok(true)
    }
}
