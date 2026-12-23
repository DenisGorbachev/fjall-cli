use errgonomic::{handle, handle_bool, handle_opt};
use std::io::Error as IoError;
use std::num::ParseIntError;
use std::string::FromUtf8Error;
use tempfile::TempDir;
use thiserror::Error;
use xshell::{Shell, cmd};

#[test]
fn full_cli_flow() -> Result<(), FullCliFlowError> {
    use FullCliFlowError::*;
    let bin = env!("CARGO_BIN_EXE_fjall");
    let temp_dir = handle!(TempDir::with_prefix("fjall_cli"), TempDirWithPrefixFailed);
    let db_path = temp_dir.path();
    let sh = handle!(Shell::new(), ShellNewFailed);
    let sh = sh.with_var("FJALL_DB", db_path);

    handle!(cmd!(sh, "{bin} keyspace items insert key value").run(), InsertRunFailed);

    let output = handle!(cmd!(sh, "{bin} keyspace items len").output(), LenOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), LenUtf8Failed);
    assert_eq!(stdout, "1\n");

    let output = handle!(cmd!(sh, "{bin} keyspace-count").output(), KeyspaceCountOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), KeyspaceCountUtf8Failed);
    assert_eq!(stdout, "1\n");

    let output = handle!(
        cmd!(sh, "{bin} keyspace items contains key")
            .ignore_status()
            .output(),
        ContainsExistingOutputFailed
    );
    handle_bool!(!output.stdout.is_empty(), ContainsExistingStdoutNotEmpty);
    let status = handle_opt!(output.status.code(), ContainsExistingStatusMissing);
    assert_eq!(status, 0);

    let output = handle!(
        cmd!(sh, "{bin} keyspace items contains missing")
            .ignore_status()
            .output(),
        ContainsMissingOutputFailed
    );
    handle_bool!(!output.stdout.is_empty(), ContainsMissingStdoutNotEmpty);
    let status = handle_opt!(output.status.code(), ContainsMissingStatusMissing);
    assert_eq!(status, 127);

    let output = handle!(cmd!(sh, "{bin} keyspace items get key").output(), GetOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), GetUtf8Failed);
    assert_eq!(stdout, "value");

    let output = handle!(cmd!(sh, "{bin} keyspace items iter").output(), IterOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), IterUtf8Failed);
    assert_eq!(stdout, "keyvalue");

    let output = handle!(cmd!(sh, "{bin} keyspace items disk-size").output(), DiskSizeOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), DiskSizeUtf8Failed);
    let disk_size = handle!(stdout.trim().parse::<u64>(), DiskSizeParseFailed);
    handle_bool!(disk_size == 0, DiskSizeWasZero);

    let output = handle!(cmd!(sh, "{bin} list-keyspace-names").output(), KeyspaceListOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), KeyspaceListUtf8Failed);
    assert_eq!(stdout, "items\n");

    handle!(cmd!(sh, "{bin} keyspace items clear").run(), ClearRunFailed);

    let output = handle!(cmd!(sh, "{bin} keyspace items iter").output(), IterAfterClearOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), IterAfterClearUtf8Failed);
    assert_eq!(stdout, "");

    let output = handle!(cmd!(sh, "{bin} keyspace items disk-size").output(), DiskSizeAfterClearOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), DiskSizeAfterClearUtf8Failed);
    let disk_size = handle!(stdout.trim().parse::<u64>(), DiskSizeAfterClearParseFailed);
    handle_bool!(disk_size != 0, DiskSizeAfterClearWasNotZero);

    let output = handle!(cmd!(sh, "{bin} keyspace items len").output(), LenAfterClearOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), LenAfterClearUtf8Failed);
    assert_eq!(stdout, "0\n");

    handle!(cmd!(sh, "{bin} keyspace items delete").run(), DeleteRunFailed);

    let output = handle!(cmd!(sh, "{bin} keyspace-count").output(), KeyspaceCountAfterDeleteOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), KeyspaceCountAfterDeleteUtf8Failed);
    assert_eq!(stdout, "0\n");

    let output = handle!(cmd!(sh, "{bin} list-keyspace-names").output(), KeyspaceListAfterDeleteOutputFailed);
    let stdout = handle!(String::from_utf8(output.stdout), KeyspaceListAfterDeleteUtf8Failed);
    assert_eq!(stdout, "");

    Ok(())
}

#[derive(Error, Debug)]
pub enum FullCliFlowError {
    #[error("failed to create shell")]
    ShellNewFailed { source: xshell::Error },

    #[error("failed to create temp dir")]
    TempDirWithPrefixFailed { source: IoError },

    #[error("failed to run insert command")]
    InsertRunFailed { source: xshell::Error },

    #[error("failed to run len command")]
    LenOutputFailed { source: xshell::Error },

    #[error("failed to decode len output as utf-8")]
    LenUtf8Failed { source: FromUtf8Error },

    #[error("failed to run keyspace-count command")]
    KeyspaceCountOutputFailed { source: xshell::Error },

    #[error("failed to decode keyspace-count output as utf-8")]
    KeyspaceCountUtf8Failed { source: FromUtf8Error },

    #[error("failed to run contains command for existing key")]
    ContainsExistingOutputFailed { source: xshell::Error },

    #[error("contains command wrote to stdout for existing key")]
    ContainsExistingStdoutNotEmpty {},

    #[error("contains command exit status missing for existing key")]
    ContainsExistingStatusMissing {},

    #[error("failed to run contains command for missing key")]
    ContainsMissingOutputFailed { source: xshell::Error },

    #[error("contains command wrote to stdout for missing key")]
    ContainsMissingStdoutNotEmpty {},

    #[error("contains command exit status missing for missing key")]
    ContainsMissingStatusMissing {},

    #[error("failed to run get command")]
    GetOutputFailed { source: xshell::Error },

    #[error("failed to decode get output as utf-8")]
    GetUtf8Failed { source: FromUtf8Error },

    #[error("failed to run iter command")]
    IterOutputFailed { source: xshell::Error },

    #[error("failed to decode iter output as utf-8")]
    IterUtf8Failed { source: FromUtf8Error },

    #[error("failed to run disk-size command")]
    DiskSizeOutputFailed { source: xshell::Error },

    #[error("failed to decode disk-size output as utf-8")]
    DiskSizeUtf8Failed { source: FromUtf8Error },

    #[error("failed to parse disk-size output as integer")]
    DiskSizeParseFailed { source: ParseIntError },

    #[error("disk-size output was zero after inserting data")]
    DiskSizeWasZero {},

    #[error("failed to run list-keyspace-names command")]
    KeyspaceListOutputFailed { source: xshell::Error },

    #[error("failed to decode list-keyspace-names output as utf-8")]
    KeyspaceListUtf8Failed { source: FromUtf8Error },

    #[error("failed to run clear command")]
    ClearRunFailed { source: xshell::Error },

    #[error("failed to run iter command after clear")]
    IterAfterClearOutputFailed { source: xshell::Error },

    #[error("failed to decode iter output after clear as utf-8")]
    IterAfterClearUtf8Failed { source: FromUtf8Error },

    #[error("failed to run disk-size command after clear")]
    DiskSizeAfterClearOutputFailed { source: xshell::Error },

    #[error("failed to decode disk-size output after clear as utf-8")]
    DiskSizeAfterClearUtf8Failed { source: FromUtf8Error },

    #[error("failed to parse disk-size output after clear as integer")]
    DiskSizeAfterClearParseFailed { source: ParseIntError },

    #[error("disk-size output was not zero after clearing data")]
    DiskSizeAfterClearWasNotZero {},

    #[error("failed to run len command after clear")]
    LenAfterClearOutputFailed { source: xshell::Error },

    #[error("failed to decode len output after clear as utf-8")]
    LenAfterClearUtf8Failed { source: FromUtf8Error },

    #[error("failed to run delete command")]
    DeleteRunFailed { source: xshell::Error },

    #[error("failed to run keyspace-count command after delete")]
    KeyspaceCountAfterDeleteOutputFailed { source: xshell::Error },

    #[error("failed to decode keyspace-count output after delete as utf-8")]
    KeyspaceCountAfterDeleteUtf8Failed { source: FromUtf8Error },

    #[error("failed to run list-keyspace-names command after delete")]
    KeyspaceListAfterDeleteOutputFailed { source: xshell::Error },

    #[error("failed to decode list-keyspace-names output after delete as utf-8")]
    KeyspaceListAfterDeleteUtf8Failed { source: FromUtf8Error },
}
