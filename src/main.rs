mod parser;
use std::io;
use std::net::{ TcpListener, TcpStream };
use parser::{ Request, Response };

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:8000")?;
    println!("Server listening on 0.0.0.0:8000...");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_connection(stream) {
                    eprintln!("Connection error: {e}");
                }
            }
            Err(e) => {
                eprintln!("Failed to accept connection: {e}");
            }
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
    let request = Request::from_stream(&mut stream)?;
    let res = Response::ok_text("Hello World");
    res.write_to(&mut stream)?;

    Ok(())
}
