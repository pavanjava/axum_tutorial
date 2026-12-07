async fn slow_hello() -> String{
    "hello world!".to_string()
}

#[tokio::main]
async fn main(){
    let greeting = slow_hello().await;
    println!("{}", greeting);
}