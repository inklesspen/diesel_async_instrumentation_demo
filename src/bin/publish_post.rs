use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async_instrumentation_demo::models::Post;
use diesel_async_instrumentation_demo::*;
use std::env::args;

#[tokio::main]
async fn main() {
    init_logging();
    use diesel_async_instrumentation_demo::schema::posts::dsl::{posts, published};

    let id = args()
        .nth(1)
        .expect("publish_post requires a post id")
        .parse::<i32>()
        .expect("Invalid ID");
    let connection = &mut establish_async_connection();

    let post = diesel::update(posts.find(id))
        .set(published.eq(true))
        .returning(Post::as_returning())
        .get_result(connection)
        .await
        .unwrap();

    println!("Published post {}", post.title);
}
