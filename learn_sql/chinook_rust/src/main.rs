use rusqlite::{params, Connection, Result};

//Описываем структуру под нужные столбцы
#[derive(Debug)]
struct Customer{
    first_name: String,
    last_name: String,
    email: String,
}

struct TrackInfo {
    id: i64,
    name: String,
    composer: Option<String>,
    duration_min: f64,
}

fn learn_db_request() -> Result<()>{
    //1. Открываем соединение с файлом БД
    let conn = Connection::open("chinook.db")?;

    //2. Готовим SQL запрос (используем ?1 для безопасной подстановки параметров)
    let mut stmt = conn.prepare(
        "SELECT FirstName, LastName, Email
        FROM customers
        WHERE Country = ?1
        ORDER BY LastName;",
    )?;

    //3. Выполняем запром и преобразуем каждую строку в структуру Customer
    let customer_iter = stmt.query_map(["Brazil"], |row| {
        Ok(Customer {
            first_name: row.get(0)?,
            last_name: row.get(1)?,
            email: row.get(2)?,
        })
    } )?;

    //4. Выводим реультат
    for customer in customer_iter {
        let c = customer?;
        println!("{} {} - {}", c.first_name, c.last_name, c.email);
    }

    Ok(())

}

fn get_longest_tracks(conn: &Connection, min_minutes:f64, limit: i64) -> Result<Vec<TrackInfo>> {

    let mut rqst = conn.prepare("
    SELECT TrackId, Name, Composer, Milliseconds / 60000.0
    FROM tracks
    WHERE (Milliseconds / 60000.0) > ?1
    ORDER BY Milliseconds DESC
    LIMIT ?2;
    ",)?;

    let track_qst = rqst.query_map(params![min_minutes, limit], |row|{
        Ok(TrackInfo{
            id: row.get(0)?,
            name: row.get(1)?,
            composer: row.get(2)?,
            duration_min: row.get(3)?,
        })
    })?;

    let mut tracks = Vec::new();

    for trackInfo in track_qst{
        let ti = trackInfo?;
        tracks.push(ti);
    }

    Ok(tracks)

}


fn main() -> Result<()>{

    let conn = Connection::open("chinook.db")?;

    learn_db_request();

    println!("--------------------Next func--------------------");

    let tracks = get_longest_tracks(&conn, 10.0, 3)?;

    println!("--- Top 3 tracks longer for 3 minutes ---");
    for ti in tracks {
        let composer = ti.composer.as_deref().unwrap_or("Not specified");
        println!("[{}] {} | Композитор: {} | {:.2} мин.", ti.id, ti.name, composer, ti.duration_min)
    }

    Ok(())
}