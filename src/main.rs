#[macro_use]
extern crate rocket;

#[get("/")]
fn index() -> &'static str {
    "Hello, <b>world!</b>"
}

#[get("/")]
fn get_login() -> &'static str {
    "Login"
}

#[get("/")]
fn main_blog_page() -> &'static str {
    "Main blog page!"
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .mount("/", routes![index])
        .mount("/login", routes![get_login])
        .mount("/blog", routes![main_blog_page])
}

