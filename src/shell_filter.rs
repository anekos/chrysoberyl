
use std::io::{Write, BufReader, BufRead, BufWriter};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Sender, channel};
use std::thread::spawn;

use crate::logger;
use crate::operation::Operation;



pub fn start(command_line: Vec<String>, tx: Sender<Operation>) {
    spawn(move || main(command_line, tx));
}

fn main(command_line: Vec<String>, tx: Sender<Operation>) {
    let mut command = Command::new("setsid");
    command.args(command_line);
    command.stdin(Stdio::piped());
    command.stdout(Stdio::piped());

    let mut child = command.spawn().unwrap();

    let stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();

    let stdout_handle = spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            match Operation::parse(&line) {
                Ok(op) =>
                    tx.send(op).unwrap(),
                Err(err) =>
                    puts_error!(err, "at" => "filter", "for" => &line),
            }
        }
    });

    let (tx, rx) = channel();
    let output_handle = logger::register(tx);

    let stdin_handle = spawn(move || {
        let mut writer = BufWriter::new(stdin);
        while let Ok(s) = rx.recv() {
            if writer.write_fmt(format_args!("{}\n", s)).is_err() || writer.flush().is_err() {
                return;
            }
        }
    });

    stdout_handle.join().unwrap();
    stdin_handle.join().unwrap();

    logger::unregister(output_handle);

    if let Err(err) = child.wait() {
        puts_error!(err, "at" => "filter/wait");
    }
}
