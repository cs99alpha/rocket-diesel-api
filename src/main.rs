#[macro_use] extern crate rocket;

pub mod model;
pub mod schema;

use self::schema::items::dsl::*;
use crate::model::Item;
use crate::model::NewItem; 

use serde::{Serialize, Deserialize};
use dotenv::dotenv;
use rocket::response::status::{Created, NoContent, NotFound};
use rocket::serde::json::Json;
use diesel::prelude::*;
use rocket_sync_db_pools::{database, diesel};

#[derive(Serialize, Deserialize, Debug)]
#[serde(crate = "rocket::serde")]
pub struct ApiError {
    pub details: String,
}
#[database("my_db")] 
struct MyDatabase(diesel::PgConnection);

#[get("/item/<other_uuid>")]
async fn get_result(db: MyDatabase, other_uuid: i32) -> Result<Json<Item>, NotFound<Json<ApiError>>> {
    
    db
        .run(move |c| items.filter(uuid.eq(other_uuid)).first(c))
        .await
        .map(Json)
        .map_err(|e| {
            NotFound(Json(ApiError {
                details: e.to_string(),
            }))
        })
}

#[post("/", data = "<item>")]
async fn put_result(db: MyDatabase, item: Json<NewItem>) -> Result<Created<Json<Item>>, Json<ApiError>> {
    db
        .run(move |c| {
            diesel::insert_into(items)
                .values(&item.into_inner())
                .get_result(c)
        })
        .await.map(|a| Created::new("/").body(Json(a)))
        .map_err(|e| {
            Json(ApiError{
                details: e.to_string(),
            })
        })
}


#[launch]
fn rocket() -> _ {
    dotenv().ok();

    rocket::build()
        .attach(MyDatabase::fairing())
        .mount("/", routes![get_result, put_result])
}