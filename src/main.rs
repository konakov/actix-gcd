use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::Deserialize;

// Структура для приема данных из HTML-формы
#[derive(Deserialize)]
struct GcdParameters {
    n: u64,
    m: u64,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Сервер запущен на http://localhost:3000...");

    HttpServer::new(|| {
        App::new()
            .service(get_index) // Регистрация главной страницы
            .service(post_gcd)  // Регистрация обработчика формы
    })
    .bind(("127.0.0.1", 3000))?
    .run()
    .await
}

// Отображение формы (GET запрос)
#[get("/")]
async fn get_index() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(
            r#"
            <title>GCD Calculator</title>
            <form action="/gcd" method="post">
                <p>Введите два числа, чтобы найти их наибольший общий делитель:</p>
                <input type="number" name="n" placeholder="Число n" required/>
                <input type="number" name="m" placeholder="Число m" required/>
                <button type="submit">Вычислить НОД</button>
            </form>
            "#,
        )
}

// Обработка данных формы (POST запрос)
#[post("/gcd")]
async fn post_gcd(form: web::Form<GcdParameters>) -> impl Responder {
    if form.n == 0 || form.m == 0 {
        return HttpResponse::BadRequest()
            .content_type("text/html; charset=utf-8")
            .body("Ошибка: НОД с нулем — это скучно (и математически неоднозначно).");
    }

    let result = gcd(form.n, form.m);

    let response = format!(
        "Наибольший общий делитель чисел {} и {} равен <b>{}</b>\n\
        <br><br><a href='/'>Назад</a>",
        form.n, form.m, result
    );

    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(response)
}

// Реализация алгоритма Евклида
fn gcd(mut n: u64, mut m: u64) -> u64 {
    assert!(n != 0 && m != 0);
    while m != 0 {
        if m < n {
            std::mem::swap(&mut m, &mut n);
        }
        m %= n;
    }
    n
}
