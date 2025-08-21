This is a slightly modified version of https://github.com/diesel-rs/diesel/tree/v2.2.12/examples/sqlite/getting_started_step_3.

I created it to isolate an issue I'm having with diesel's instrumentation api.

## Usage

```
$ echo "DATABASE_URL=file:test.db" > .env
$ diesel migration run

$ cargo run --bin show_posts

$ cargo run --bin write_post
# write your post

$ cargo run --bin publish_post 1

$ cargo run --bin show_posts
# your post will be printed here

# Delete post with given title
$ cargo run --bin delete_post "title of post to delete"

$ cargo run --bin show_posts
# observe that no posts are shown
```
