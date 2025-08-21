use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async_instrumentation_demo::models::*;
use diesel_async_instrumentation_demo::*;

#[tokio::main]
async fn main() {
    init_logging();
    use diesel_async_instrumentation_demo::schema::posts::dsl::*;

    let connection = &mut establish_async_connection();
    let results = posts
        .filter(published.eq(true))
        .limit(5)
        .select(Post::as_select())
        .load(connection)
        .await
        .expect("Error loading posts");

    println!("Displaying {} posts", results.len());
    for post in results {
        println!("{}", post.title);
        println!("----------\n");
        println!("{}", post.body);
    }
}
