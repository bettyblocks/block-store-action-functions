use monty::MontyRun;
use monty_types::{CompileOptions, PrintWriter, ResourceLimits, ResourceTracker};
use std::time::Duration;

const SCRIPT_NAME: &str = "main.py";
const MAX_RUN_TIME: Duration = Duration::from_secs(5);
const MAX_PRINT_BYTES: usize = 1 << 20;

#[derive(Debug)]
pub struct RunResult {
    pub value: String,
    pub stdout: String,
}

pub fn run(code: &str) -> Result<RunResult, String> {
    let mut runner = MontyRun::new(
        code.to_owned(),
        SCRIPT_NAME,
        vec![],
        CompileOptions::default(),
    )
    .map_err(|e| e.to_string())?;

    let limits = ResourceLimits {
        max_feed_duration: Some(MAX_RUN_TIME),
        ..ResourceLimits::default()
    };
    let mut stdout = String::new();
    let value = runner
        .run(
            vec![],
            ResourceTracker::new(limits),
            PrintWriter::CollectString(&mut stdout, Some(MAX_PRINT_BYTES)),
        )
        .map_err(|e| e.to_string())?;

    Ok(RunResult {
        value: value.to_string(),
        stdout,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_final_expression() {
        assert_eq!(run("1 + 2").unwrap().value, "3");
    }

    #[test]
    fn collects_stdout() {
        assert_eq!(run("print('hi')").unwrap().stdout, "hi\n");
    }

    #[test]
    fn reports_syntax_errors() {
        assert!(run("def (").is_err());
    }

    #[test]
    fn reports_runtime_errors() {
        assert!(run("1 / 0").unwrap_err().contains("ZeroDivisionError"));
    }

    #[test]
    fn stops_runaway_loops() {
        assert!(run("while True: pass").unwrap_err().contains("time limit"));
    }
}
