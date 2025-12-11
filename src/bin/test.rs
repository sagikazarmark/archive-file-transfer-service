use opendal::layers::LoggingLayer;
use opendal::Operator;
use typed_path::UnixPathBuf;
use url::Url;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // let op = Operator::from_uri("s3://bucket").unwrap();
    // let op = op.layer(LoggingLayer::default());

    // match op.read("hello.txt").await {
    //     Ok(content) => println!("{}", String::from_utf8_lossy(&content.to_bytes())),
    //     Err(e) => eprintln!("Error reading file: {}", e),
    // }

    let mut url = Url::parse("https://example.com/file.txt").unwrap();

    url.path_segments_mut().unwrap().pop();

    println!("URL: {}", url.to_string());

    let path = UnixPathBuf::from("asd/dsa/../");

    println!("Path: {}", path.to_string());
}
