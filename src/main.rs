use axum::{ Router, routing::{get, post}
};
mod vehicle;


#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new()
        .route("/vehicle", get(vehicle::vehicle_get))
        .route("/vehicle",post(vehicle::vehicle_post));


    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:2000").await.unwrap();


    axum::serve(listener, app).await.unwrap();
}
