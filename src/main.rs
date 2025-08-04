use std::{env, io::{self, BufRead, BufReader, Result, Write}, net::TcpListener, thread};

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let addr = &args[1];
    let port = &args[2];

    let listener = TcpListener::bind(format!("{}:{}", addr, port))?;

    println!("Server listening on {}:{}", addr, port);

    for stream in listener.incoming() {
        let mut stream = stream?;
        println!("New client connected!");

        let mut stream_clone = stream.try_clone()?;
        thread::spawn(move || {
            let reader = BufReader::new(&mut stream_clone);

            for line in reader.lines() {
                match line {
                    Ok(res) => if res.as_bytes() == b"\0" {
                        break;
                    } else {
                        println!("{}", res);
                    }
                    Err(_) => break
                }
            }
        });

        loop {
            io::stdout().flush()?;
            
            let mut server_cmd = String::new();

            io::stdin().read_line(&mut server_cmd)?;

            stream.write_all(server_cmd.as_bytes())?;

            stream.flush()?;
        }
    }

    Ok(())
}
