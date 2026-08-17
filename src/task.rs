// Copyright (C) 2021-22 Arc676/Alessandro Vinciguerra <alesvinciguerra@gmail.com>

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation (version 3).

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program. If not, see <http://www.gnu.org/licenses/>.

use std::ffi::OsStr;
use std::fmt::Debug;
use std::path::PathBuf;
use std::process::Command;
use std::result::Result;

use chrono::Utc;
use std::fs;
use typify::import_types;

import_types!("task.json");

impl Task {
    fn path_to_string<T>(p: &T) -> String
    where
        T: ?Sized + AsRef<OsStr> + Debug,
    {
        match PathBuf::from(p).to_str() {
            Some(path) => path.to_string(),
            None => format!("(Non-Unicode path {:?})", p),
        }
    }

    pub fn run_task(&self, quiet: bool, debug: bool, dry_run: bool) -> Result<(), String> {
        let mut args = vec![String::from("--exclude"), String::from(".*")];
        args.push(String::from(match self.update {
            true => "-ru",
            false => "-rt",
        }));
        if !quiet {
            args.push(String::from("-h"));
            args.push(String::from("--progress"));
            args.push(String::from("--verbose"));
        }

        if let Some(path) = &self.files_from {
            args.push(format!("--files-from={}", Task::path_to_string(path)));
        }
        if let Some(path) = &self.exclude_from {
            args.push(format!("--exclude-from={}", Task::path_to_string(path)));
        }
        if let Some(path) = &self.include_from {
            args.push(format!("--include-from={}", Task::path_to_string(path)));
        }
        if self.exclude_others {
            args.push(String::from("--exclude"));
            args.push(String::from("*"));
        }

        if let Some(paths) = &self.link_destinations {
            for path in paths.iter() {
                args.push(format!("--link-dest={}", Task::path_to_string(path)));
            }
        }
        if let Some(paths) = &self.compare_destinations {
            for path in paths.iter() {
                args.push(format!("--compare-dest={}", Task::path_to_string(path)));
            }
        }
        if let Some(path) = &self.backup_path {
            match fs::read_dir(path) {
                Ok(iterator) => {
                    for entry in iterator {
                        if let Ok(dir) = entry {
                            if dir.path().is_dir() {
                                args.push(format!(
                                    "--compare-dest={}",
                                    Task::path_to_string(&dir.path())
                                ));
                            }
                        }
                    }
                }
                Err(why) => {
                    return Err(format!("Failed to read backup directory: {}", why));
                }
            };
        }
        if dry_run {
            args.push(String::from("--dry-run"));
        }
        args.push(Task::path_to_string(&self.source));
        if self.update {
            args.push(Task::path_to_string(&self.destination));
        } else {
            args.push(format!(
                "{}/{}",
                Task::path_to_string(&self.destination),
                Utc::now().format("%Y-%m-%d--%H_%M")
            ));
        }
        if debug {
            println!("DEBUG: rsync {}", args.join(" "));
            return Ok(());
        }
        let mut cmd = Command::new("rsync");
        match cmd.args(args).spawn() {
            Ok(mut child) => match child.wait() {
                Ok(status) => match status.success() {
                    true => Ok(()),
                    false => Err(format!(
                        "rsync failed with exit code {}",
                        match status.code() {
                            Some(code) => format!("{}", code),
                            None => String::from("(?)"),
                        }
                    )),
                },
                Err(why) => Err(format!("Failed to run rsync: {}", why)),
            },
            Err(why) => Err(format!("Failed to run rsync: {}", why)),
        }
    }

    pub fn should_confirm(&self) -> bool {
        self.always_confirm
    }

    pub fn is_update_task(&self) -> bool {
        self.update
    }

    pub fn get_id(&self) -> &str {
        self.id.as_str()
    }

    pub fn get_description(&self) -> String {
        format!("{} -> {}", self.source, self.destination)
    }
}
