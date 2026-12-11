use regex::Regex;
use sd_notify::{notify, NotifyState};
use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{ChildStdout, ChildStderr, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn watch_stream<R: io::Read + Send + 'static>(
    reader: R,
    regex: Regex,
    notified: Arc<AtomicBool>,
    to_stderr: bool,
) -> thread::JoinHandle<io::Result<()>> {
    thread::spawn(move || {
        let mut buf_reader = BufReader::new(reader);
        let mut line = String::new();

        loop {
            line.clear();
            let bytes_read = buf_reader.read_line(&mut line)?;
            if bytes_read == 0 {
                break;
            }

            if to_stderr {
                let mut err = io::stderr().lock();
                err.write_all(line.as_bytes())?;
                err.flush()?;
            } else {
                let mut out = io::stdout().lock();
                out.write_all(line.as_bytes())?;
                out.flush()?;
            }

            let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
            if regex.is_match(trimmed)
                && notified
                    .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
            {
                if let Err(e) = notify(&[NotifyState::Ready]) {
                    eprintln!("sd-ready-watch: failed to send READY=1: {e}");
                }
            }
        }

        Ok(())
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let pattern = args
        .next()
        .ok_or("Usage: sd-ready-watch <regex> <command> [args...]")?;
    let program = args
        .next()
        .ok_or("Usage: sd-ready-watch <regex> <command> [args...]")?;
    let cmd_args: Vec<String> = args.collect();

    let regex = Regex::new(&pattern)?;
    let notified = Arc::new(AtomicBool::new(false));

    let mut child = Command::new(&program)
        .args(&cmd_args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout: ChildStdout = child.stdout.take().expect("stdout should be piped");
    let stderr: ChildStderr = child.stderr.take().expect("stderr should be piped");

    let stdout_handle = watch_stream(stdout, regex.clone(), Arc::clone(&notified), false);
    let stderr_handle = watch_stream(stderr, regex, Arc::clone(&notified), true);

    let status = child.wait()?;
    stdout_handle.join().expect("stdout thread panicked")?;
    stderr_handle.join().expect("stderr thread panicked")?;

    if let Some(code) = status.code() {
        std::process::exit(code);
    }

    Ok(())
}

