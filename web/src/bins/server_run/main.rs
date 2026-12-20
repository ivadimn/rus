use web::Server;

fn main() {
    let server = Server::new("127.0.0.1:7878");
    let _ = server.start();
}