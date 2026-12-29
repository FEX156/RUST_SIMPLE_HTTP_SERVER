use std::io::{ BufReader, prelude::* };
use std::net::{ TcpListener, TcpStream };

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

fn handle_connection(stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);

    // 1. Read request line
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;

    // 2. Read headers
    let mut content_length = 0usize;

    loop {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line)?;

        if bytes_read == 0 {
            break;
        }

        if line == "\r\n" || line == "\n" {
            break;
        }

        if let Some((key, value)) = line.trim().split_once(':') {
            if key.eq_ignore_ascii_case("content-length") {
                content_length = value
                    .trim()
                    .parse()
                    .map_err(|_|
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Invalid Content-Length"
                        )
                    )?;
            }
        }
    }

    // 3. Read body
    let mut body = vec![0; content_length];
    reader.read_exact(&mut body)?;

    println!("Request line: {}", request_line.trim());
    println!("Body: {}", String::from_utf8_lossy(&body));

    // 4. Send HTTP response
    let response =
        "HTTP/1.1 200 OK\r\n\
         Content-Length: 11\r\n\
         Connection: close\r\n\
         \r\n\
         Hello World";

    reader.get_mut().write_all(response.as_bytes())?;

    Ok(())
}
