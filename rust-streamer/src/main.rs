use std::env;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::process;

const BUFFER_SIZE: usize = 64 * 1024; // 64 KB

fn main() {
    let args = parse_args_or_exit();

    if let Err(e) = stream_range(&args.file, args.start, args.end) {
        eprintln!("error: {}", e);
        process::exit(1);
    }
}

struct Args {
    file: String,
    start: u64,
    end: u64,
}

fn parse_args_or_exit() -> Args {
    let mut file: Option<String> = None;
    let mut start: Option<u64> = None;
    let mut end: Option<u64> = None;

    let mut iter = env::args().skip(1);

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--file" => {
                file = iter.next();
            }
            "--start" => {
                start = iter.next().and_then(|v| v.parse().ok());
            }
            "--end" => {
                end = iter.next().and_then(|v| v.parse().ok());
            }
            _ => {}
        }
    }

    let file = file.unwrap_or_else(|| usage_and_exit("missing --file"));
    let start = start.unwrap_or_else(|| usage_and_exit("missing or invalid --start"));
    let end = end.unwrap_or_else(|| usage_and_exit("missing or invalid --end"));

    if start > end {
        usage_and_exit("--start must be <= --end");
    }

    Args { file, start, end }
}

fn usage_and_exit(msg: &str) -> ! {
    eprintln!("error: {}", msg);
    eprintln!("usage: rust-streamer --file <path> --start <byte> --end <byte>");
    process::exit(1);
}

fn stream_range(path: &str, start: u64, end: u64) -> io::Result<()> {
    eprintln!(
        "[stream_range] path={}, start={}, end={}, total_bytes={}",
        path,
        start,
        end,
        end - start + 1
    );

    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(start))?;

    let mut remaining = end - start + 1;
    let mut buffer = vec![0u8; BUFFER_SIZE];
    let mut stdout = io::stdout();

    let mut total_written: u64 = 0;
    let mut iteration: u64 = 0;

    while remaining > 0 {
        iteration += 1;

        let to_read = std::cmp::min(remaining as usize, BUFFER_SIZE);
        let read_bytes = file.read(&mut buffer[..to_read])?;

        if read_bytes == 0 {
            eprintln!(
                "[iter {}] EOF reached early, remaining={}",
                iteration, remaining
            );
            break;
        }

        stdout.write_all(&buffer[..read_bytes])?;

        remaining -= read_bytes as u64;
        total_written += read_bytes as u64;

        eprintln!(
            "[iter {}] requested={} read={} written_total={} remaining={}",
            iteration,
            to_read,
            read_bytes,
            total_written,
            remaining
        );
    }

    eprintln!(
        "[stream_range] completed, total_written={}",
        total_written
    );

    Ok(())
}

