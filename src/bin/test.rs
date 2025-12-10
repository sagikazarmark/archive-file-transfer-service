use opendal::layers::LoggingLayer;
use opendal::Operator;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let op = Operator::from_uri("s3://bucket").unwrap();
    let op = op.layer(LoggingLayer::default());

    match op.read("hello.txt").await {
        Ok(content) => println!("{}", String::from_utf8_lossy(&content.to_bytes())),
        Err(e) => eprintln!("Error reading file: {}", e),
    }
}
