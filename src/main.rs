

use axum::{
    Router, routing::{delete, get, post,put,patch}
};
mod db;
mod models;
mod routes;



#[tokio::main]
async fn main() {
    let db = db::init_db().unwrap();

    let app = Router::new().route("/", get( || async {"My Todo App"}))
    .route("/todo/", get(routes::get_todos_route))
    .route("/todo/", post(routes::create_todo_route))
    .route("/todo/{id}", get(routes::get_todo_route))
    .route("/todo/{id}", delete(routes::delete_todo_route))
    .route("/todo/{id}", put(routes::update_todo_route))
    .route("/todo/{id}", patch(routes::patch_todo_route)).with_state(db);

//     // run our app with hyper, listening globally on port 4000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:4000").await.unwrap();
    axum::serve(listener, app).await.unwrap();

}
