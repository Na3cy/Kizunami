use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, MAIN_DB, OpenFlags, backup::Progress};

const DATABASE: &str = "kizunami.db";
const BACKUPS: &str = "backups";

/// Change number 1 comes first. Only add to the end. Never edit one that has been released.
const CHANGES: &[&str] = &["
    CREATE TABLE watch_history (
        id INTEGER PRIMARY KEY,
        source TEXT NOT NULL,
        original_title TEXT NOT NULL,
        show TEXT,
        season INTEGER,
        episode INTEGER,
        episode_title TEXT,
        started_at INTEGER NOT NULL, -- Unix time in seconds, UTC
        watched_seconds INTEGER NOT NULL CHECK (watched_seconds >= 0),
        length_seconds INTEGER CHECK (length_seconds > 0)
    ) STRICT;
"];

// Messages leave out the cause because SQLite can include the file path in it.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("Could not create the Kizunami data folder. Check your disk space and permissions.")]
    Folder(#[source] std::io::Error),
    #[error("Could not read your watch history. Restart Kizunami and try again.")]
    Open(#[source] rusqlite::Error),
    #[error(
        "Your watch history comes from a newer Kizunami (version {found}, this one reads up to {supported}). Update Kizunami and try again."
    )]
    Newer { found: usize, supported: usize },
    #[error("Could not back up your watch history, so it was not upgraded. {0}")]
    Backup(#[from] BackupError),
    #[error(
        "Could not upgrade your watch history to version {version}. Your earlier data is safe."
    )]
    Upgrade {
        version: usize,
        source: rusqlite::Error,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("Check your disk space and permissions.")]
    File(#[from] std::io::Error),
    #[error("The copy could not be written or read back.")]
    Copy(#[from] rusqlite::Error),
    #[error("The copy did not match the original.")]
    Damaged,
}

/// Opens the watch history in `folder`, creating or upgrading it if needed.
pub fn open(folder: &Path) -> Result<Connection, StorageError> {
    open_with(folder, CHANGES)
}

fn open_with(folder: &Path, changes: &[&str]) -> Result<Connection, StorageError> {
    fs::create_dir_all(folder).map_err(StorageError::Folder)?;
    let mut database = Connection::open(folder.join(DATABASE)).map_err(StorageError::Open)?;
    let current = version(&database).map_err(StorageError::Open)?;
    if current > changes.len() {
        return Err(StorageError::Newer {
            found: current,
            supported: changes.len(),
        });
    }
    if current > 0 && current < changes.len() {
        back_up(&database, &folder.join(BACKUPS), current)?;
    }
    for (index, change) in changes.iter().enumerate().skip(current) {
        let version = index + 1;
        apply(&mut database, change, version)
            .map_err(|source| StorageError::Upgrade { version, source })?;
    }
    Ok(database)
}

fn version(database: &Connection) -> rusqlite::Result<usize> {
    let version: u32 = database.pragma_query_value(None, "user_version", |row| row.get(0))?;
    Ok(version as usize)
}

/// Saves the change and its number together, or neither.
fn apply(database: &mut Connection, change: &str, version: usize) -> rusqlite::Result<()> {
    let transaction = database.transaction()?;
    transaction.execute_batch(change)?;
    transaction.pragma_update(None, "user_version", version as u32)?;
    transaction.commit()
}

/// Gives the copy its final name only after checking it, so a named backup is always complete.
fn back_up(database: &Connection, folder: &Path, current: usize) -> Result<PathBuf, BackupError> {
    fs::create_dir_all(folder)?;
    let unchecked = folder.join(format!("kizunami-v{current}.tmp"));
    if unchecked.try_exists()? {
        fs::remove_file(&unchecked)?;
    }
    database.backup(MAIN_DB, &unchecked, None::<fn(Progress)>)?;
    check(&unchecked, current)?;
    let finished = folder.join(format!("kizunami-v{current}.db"));
    fs::rename(&unchecked, &finished)?;
    Ok(finished)
}

fn check(copy: &Path, expected: usize) -> Result<(), BackupError> {
    let copy = Connection::open_with_flags(copy, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let health: String = copy.pragma_query_value(None, "integrity_check", |row| row.get(0))?;
    if health == "ok" && version(&copy)? == expected {
        Ok(())
    } else {
        Err(BackupError::Damaged)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    use super::*;

    const ADD_RATING: &str = "ALTER TABLE watch_history ADD COLUMN rating INTEGER;";

    fn add(database: &Connection, title: &str) {
        database
            .execute(
                "INSERT INTO watch_history (source, original_title, started_at, watched_seconds)
                 VALUES ('vlc', ?1, 1767225600, 1200)",
                [title],
            )
            .unwrap();
    }

    fn titles(database: &Connection) -> Vec<String> {
        let mut query = database
            .prepare("SELECT original_title FROM watch_history ORDER BY id")
            .unwrap();
        let rows = query.query_map([], |row| row.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    }

    #[test]
    fn history_survives_reopening_without_a_needless_backup() {
        let folder = tempfile::tempdir().unwrap();
        let data = folder.path().join("not created yet");
        add(&open(&data).unwrap(), "Test Show - S01E01.mkv");
        let database = open(&data).unwrap();
        assert_eq!(titles(&database), ["Test Show - S01E01.mkv"]);
        assert_eq!(version(&database).unwrap(), CHANGES.len());
        assert!(!data.join(BACKUPS).exists());
    }

    #[test]
    fn original_title_is_required() {
        let folder = tempfile::tempdir().unwrap();
        let database = open(folder.path()).unwrap();
        let missing_title = database.execute(
            "INSERT INTO watch_history (source, started_at, watched_seconds) VALUES ('vlc', 0, 0)",
            [],
        );
        assert!(missing_title.is_err());
    }

    #[test]
    fn upgrade_keeps_history_and_a_backup_of_the_old_version() {
        let folder = tempfile::tempdir().unwrap();
        add(&open_with(folder.path(), &CHANGES[..1]).unwrap(), "Before");
        let backups = folder.path().join(BACKUPS);
        fs::create_dir(&backups).unwrap();
        fs::write(backups.join("kizunami-v1.tmp"), "left by a crash").unwrap();

        let upgraded = open_with(folder.path(), &[CHANGES[0], ADD_RATING]).unwrap();
        assert_eq!(version(&upgraded).unwrap(), 2);
        assert_eq!(titles(&upgraded), ["Before"]);
        upgraded
            .execute("UPDATE watch_history SET rating = 5", [])
            .unwrap();

        let backup = Connection::open(backups.join("kizunami-v1.db")).unwrap();
        assert_eq!(version(&backup).unwrap(), 1);
        assert_eq!(titles(&backup), ["Before"]);
        assert!(!backups.join("kizunami-v1.tmp").exists());
    }

    #[test]
    fn failed_upgrade_changes_nothing_and_can_be_retried() {
        let folder = tempfile::tempdir().unwrap();
        add(&open_with(folder.path(), &CHANGES[..1]).unwrap(), "Before");
        let broken = format!("{ADD_RATING} INSERT INTO missing VALUES (1);");
        let result = open_with(folder.path(), &[CHANGES[0], &broken]);
        assert!(matches!(
            result,
            Err(StorageError::Upgrade { version: 2, .. })
        ));

        let database = open_with(folder.path(), &CHANGES[..1]).unwrap();
        assert_eq!(titles(&database), ["Before"]);
        assert!(
            database
                .prepare("SELECT rating FROM watch_history")
                .is_err()
        );
        drop(database);

        let retried = open_with(folder.path(), &[CHANGES[0], ADD_RATING]).unwrap();
        assert_eq!(titles(&retried), ["Before"]);
    }

    #[test]
    fn failed_backup_stops_the_upgrade() {
        let folder = tempfile::tempdir().unwrap();
        add(&open_with(folder.path(), &CHANGES[..1]).unwrap(), "Before");
        fs::write(folder.path().join(BACKUPS), "a file blocks the folder").unwrap();
        let result = open_with(folder.path(), &[CHANGES[0], ADD_RATING]);
        assert!(matches!(result, Err(StorageError::Backup(_))));
        let database = open_with(folder.path(), &CHANGES[..1]).unwrap();
        assert_eq!(titles(&database), ["Before"]);
    }

    #[test]
    fn damaged_copy_is_not_accepted_as_a_backup() {
        let folder = tempfile::tempdir().unwrap();
        let database = open(folder.path()).unwrap();
        for number in 0..500 {
            add(&database, &format!("Episode {number}"));
        }
        drop(database);
        let file = folder.path().join(DATABASE);
        let mut bytes = fs::read(&file).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle..middle + 4096].fill(0xFF);
        fs::write(&file, bytes).unwrap();
        assert!(check(&file, CHANGES.len()).is_err());
    }

    #[test]
    fn newer_and_unreadable_files_are_left_untouched() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(DATABASE);
        drop(open_with(folder.path(), &[CHANGES[0], ADD_RATING]).unwrap());
        let newer = fs::read(&file).unwrap();
        let result = open_with(folder.path(), &CHANGES[..1]);
        assert!(matches!(
            result,
            Err(StorageError::Newer {
                found: 2,
                supported: 1
            })
        ));
        assert_eq!(fs::read(&file).unwrap(), newer);

        let unreadable = "not a database ".repeat(500);
        fs::write(&file, &unreadable).unwrap();
        assert!(matches!(open(folder.path()), Err(StorageError::Open(_))));
        assert_eq!(fs::read_to_string(&file).unwrap(), unreadable);
    }

    #[test]
    fn saved_history_survives_being_killed_during_a_write() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(DATABASE);
        let mut database = open(folder.path()).unwrap();
        let transaction = database.transaction().unwrap();
        for _ in 0..2_000 {
            add(&transaction, "Saved");
        }
        transaction.commit().unwrap();
        drop(database);
        let saved = fs::read(&file).unwrap();

        let mut writer = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "storage::tests::unfinished_writer"])
            .args(["--ignored", "--nocapture"])
            .env("KIZUNAMI_TEST_FOLDER", folder.path())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let output = BufReader::new(writer.stdout.take().unwrap());
        let writing = output.lines().any(|line| line.unwrap().contains("WRITING"));
        writer.kill().unwrap();
        writer.wait().unwrap();
        assert!(writing);
        // Saved rows must already be overwritten on disk, or there is nothing to recover.
        assert_ne!(fs::read(&file).unwrap(), saved);

        let database = open(folder.path()).unwrap();
        assert_eq!(titles(&database), vec!["Saved"; 2_000]);
        check(&file, CHANGES.len()).unwrap();
    }

    #[test]
    #[ignore = "started and killed by saved_history_survives_being_killed_during_a_write"]
    fn unfinished_writer() {
        let folder = std::env::var_os("KIZUNAMI_TEST_FOLDER").unwrap();
        let mut database = open(Path::new(&folder)).unwrap();
        // A tiny cache makes SQLite write to the file before the change is finished.
        database.pragma_update(None, "cache_size", 1).unwrap();
        let transaction = database.transaction().unwrap();
        transaction
            .execute("UPDATE watch_history SET original_title = 'Wrong'", [])
            .unwrap();
        println!("WRITING");
        std::thread::sleep(std::time::Duration::from_secs(60));
    }
}
