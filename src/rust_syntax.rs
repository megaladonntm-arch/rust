// rust_syntax.rs
// Полная шпаргалка по синтаксису Rust (концентрировано, с примерами)
// Это справочный файл — он не подключен к сборке, поэтому может содержать
// неиспользуемые примеры. Используй как шпаргалку.

// =====================================================================
// 1) БАЗОВАЯ СТРУКТУРА
// =====================================================================
// Файл: набор объявлений (items): функции, структуры, enum, trait, impl,
// модули, константы, статические значения и т.д.

// Атрибуты: #[...]
#[allow(dead_code)]
mod basic_module_example {
    // use ...; — импорт
    use std::fmt::{self, Display};

    // Константы (compile-time)
    pub const MAX_USERS: u32 = 10_000;

    // Статические значения (имеют фиксированный адрес)
    pub static GLOBAL_FLAG: bool = true;

    // Типы
    type UserId = u64;

    // Структуры
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct User {
        pub id: UserId,
        pub name: String,
    }

    // Реализация методов
    impl User {
        pub fn new(id: UserId, name: &str) -> Self {
            Self { id, name: name.to_string() }
        }

        pub fn id(&self) -> UserId { self.id }
    }

    // Трейт (интерфейс)
    pub trait Greet {
        fn greet(&self) -> String;
    }

    // Реализация трейта для структуры
    impl Greet for User {
        fn greet(&self) -> String {
            format!("Hello, {}", self.name)
        }
    }

    // Функции
    pub fn greet_user(u: &User) -> String { u.greet() }

    // Реализация Display через fmt
    impl Display for User {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "User(id={}, name={})", self.id, self.name)
        }
    }
}

// =====================================================================
// 2) ПЕРЕМЕННЫЕ, МУТАБЕЛЬНОСТЬ, ЗАТЕНЕНИЕ
// =====================================================================
#[allow(dead_code)]
fn variables_and_shadowing() {
    let x = 10;        // immutable
    let mut y = 20;    // mutable
    y += 1;

    // Shadowing (затенение) — новая переменная с тем же именем
    let x = x + 5;     // x теперь 15
    let x = "hello";  // x теперь &str
    let _ = x;         // чтобы не было warning
}

// =====================================================================
// 3) ТИПЫ ДАННЫХ
// =====================================================================
#[allow(dead_code)]
fn types() {
    // Целые: i8, i16, i32, i64, i128, isize
    // Беззнаковые: u8, u16, u32, u64, u128, usize
    let a: i32 = -5;
    let b: u32 = 5;

    // Вещественные: f32, f64
    let pi: f64 = 3.1415;

    // Логический
    let ok: bool = true;

    // Символ (Unicode scalar value)
    let ch: char = 'Ж';

    // Строки
    let s1: &str = "hello";        // строковый срез (обычно литерал)
    let s2: String = String::from("world");

    // Кортеж
    let tup: (i32, &str, bool) = (1, "hi", true);
    let (t1, t2, t3) = tup;
    let _ = (t1, t2, t3);

    // Массив (фикс. размер)
    let arr: [i32; 3] = [1, 2, 3];
    let _first = arr[0];

    // Срез массива
    let slice: &[i32] = &arr[0..2];
    let _ = slice;

    let _ = (a, b, pi, ok, ch, s1, s2);
}

// =====================================================================
// 4) СТРОКИ И UTF-8
// =====================================================================
#[allow(dead_code)]
fn strings() {
    let mut s = String::new();
    s.push('H');
    s.push_str("ello");

    let s2 = String::from("Rust");
    let s3 = format!("{} {}", s, s2);

    // Индексация по позиции запрещена (UTF-8)
    // let c = s3[0]; // ошибка

    // Получаем подстроку через срез
    let slice = &s3[0..4]; // аккуратно с границами UTF-8
    let _ = slice;
}

// =====================================================================
// 5) ФУНКЦИИ, ВЫРАЖЕНИЯ, ВОЗВРАТ
// =====================================================================
fn add(a: i32, b: i32) -> i32 { a + b } // выражение без ;

#[allow(dead_code)]
fn functions() {
    let x = 5;
    let y = 7;
    let z = add(x, y);
    let _ = z;

    // Блок — выражение
    let v = {
        let t = 2;
        t * 10
    };
    let _ = v;
}

// =====================================================================
// 6) УСЛОВИЯ И ЛОГИКА
// =====================================================================
#[allow(dead_code)]
fn conditionals() {
    let x = 10;
    if x > 5 {
        // ...
    } else if x == 5 {
        // ...
    } else {
        // ...
    }

    // if как выражение
    let y = if x > 0 { 1 } else { -1 };
    let _ = y;
}

// =====================================================================
// 7) ЦИКЛЫ: loop, while, for
// =====================================================================
#[allow(dead_code)]
fn loops() {
    let mut i = 0;
    loop {
        i += 1;
        if i == 3 { break; }
    }

    let mut j = 0;
    while j < 3 {
        j += 1;
    }

    for k in 0..3 { // 0,1,2
        let _ = k;
    }

    for k in 0..=3 { // 0,1,2,3
        let _ = k;
    }

    let arr = [10, 20, 30];
    for val in arr.iter() {
        let _ = val;
    }
}

// =====================================================================
// 8) MATCH, PATTERNS, IF LET, WHILE LET
// =====================================================================
#[allow(dead_code)]
fn pattern_matching() {
    let x = 3;
    match x {
        0 => {}
        1 | 2 => {}
        3..=5 => {}
        _ => {}
    }

    let opt = Some(10);
    if let Some(v) = opt {
        let _ = v;
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        let _ = top;
    }
}

// =====================================================================
// 9) OWNERSHIP, BORROWING, LIFETIMES
// =====================================================================
#[allow(dead_code)]
fn ownership() {
    let s = String::from("hello");
    let s2 = s; // move
    // println!("{}", s); // ошибка

    let s3 = s2.clone(); // глубокая копия
    let _ = s3;

    // Заимствование
    let s4 = String::from("hi");
    let len = length(&s4); // &String
    let _ = len;

    // Изменяемое заимствование
    let mut s5 = String::from("abc");
    add_exclamation(&mut s5);
}

fn length(s: &String) -> usize { s.len() }
fn add_exclamation(s: &mut String) { s.push('!'); }

// Lifetimes (пример для ссылок)
#[allow(dead_code)]
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

// =====================================================================
// 10) СТРУКТУРЫ, ENUM, OPTION, RESULT
// =====================================================================
#[allow(dead_code)]
mod structs_and_enums {
    #[derive(Debug)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }

    // Tuple struct
    pub struct Color(pub u8, pub u8, pub u8);

    // Unit-like struct
    pub struct Marker;

    #[derive(Debug)]
    pub enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(u8, u8, u8),
    }

    pub fn demo() {
        let p = Point { x: 1, y: 2 };
        let c = Color(255, 0, 0);
        let _ = (p, c, Marker);

        let m = Message::Move { x: 10, y: 20 };
        match m {
            Message::Quit => {}
            Message::Move { x, y } => { let _ = (x, y); }
            Message::Write(s) => { let _ = s; }
            Message::ChangeColor(r, g, b) => { let _ = (r, g, b); }
        }
    }
}

// =====================================================================
// 11) GENERICS, TRAITS, WHERE
// =====================================================================
#[allow(dead_code)]
fn generics() {
    // Generic function
    fn max<T: Ord>(a: T, b: T) -> T { if a > b { a } else { b } }

    let _ = max(1, 2);
    let _ = max('a', 'z');
}

// Trait with generics and where
#[allow(dead_code)]
fn trait_bounds<T>(t: T) -> String
where
    T: std::fmt::Display + Clone,
{
    format!("{}", t.clone())
}

// =====================================================================
// 12) МОДУЛИ И ВИДИМОСТЬ
// =====================================================================
#[allow(dead_code)]
mod outer {
    pub mod inner {
        pub fn foo() {}
        fn hidden() {}
        pub(super) fn visible_to_parent() {}
        pub(crate) fn visible_in_crate() {}
    }
}

// =====================================================================
// 13) use, as, pub use
// =====================================================================
#[allow(dead_code)]
mod import_demo {
    use std::collections::HashMap as Map;

    pub fn demo() {
        let mut m: Map<String, i32> = Map::new();
        m.insert("a".to_string(), 1);
        let _ = m;
    }
}

// =====================================================================
// 14) КОЛЛЕКЦИИ: Vec, HashMap, HashSet
// =====================================================================
#[allow(dead_code)]
fn collections() {
    let mut v = vec![1, 2, 3];
    v.push(4);
    let _ = v.get(1);

    use std::collections::{HashMap, HashSet};
    let mut map: HashMap<String, i32> = HashMap::new();
    map.insert("key".to_string(), 42);

    let mut set: HashSet<i32> = HashSet::new();
    set.insert(1);
    set.insert(2);
    let _ = (map, set);
}

// =====================================================================
// 15) ОБРАБОТКА ОШИБОК: Result, ?, panic!
// =====================================================================
#[allow(dead_code)]
fn errors() -> Result<(), String> {
    // Result
    let x: Result<i32, &str> = Ok(5);
    match x {
        Ok(v) => { let _ = v; }
        Err(e) => { let _ = e; }
    }

    // ? — проброс ошибки
    let v = parse_int("123")?;
    let _ = v;

    // panic! (нежелательно в библиотечном коде)
    // panic!("fatal error");

    Ok(())
}

fn parse_int(s: &str) -> Result<i32, String> {
    s.parse::<i32>().map_err(|e| e.to_string())
}

// =====================================================================
// 16) ВЛАДЕНИЕ В КОЛЛЕКЦИЯХ, ITER, INTO_ITER
// =====================================================================
#[allow(dead_code)]
fn iterators() {
    let v = vec![1, 2, 3];

    // iter() — &T
    for x in v.iter() {
        let _ = x;
    }

    // into_iter() — T (владение)
    for x in v.clone().into_iter() {
        let _ = x;
    }

    // iter_mut() — &mut T
    let mut v2 = vec![10, 20];
    for x in v2.iter_mut() {
        *x += 1;
    }
}

// =====================================================================
// 17) ЗАМЫКАНИЯ (closures)
// =====================================================================
#[allow(dead_code)]
fn closures() {
    let x = 10;
    let add_x = |y: i32| y + x; // захватывает x
    let _ = add_x(5);

    // move closure
    let s = String::from("hi");
    let consume = move || s.len();
    let _ = consume();
}

// =====================================================================
// 18) ПАТТЕРНЫ: struct destructuring, ref, mut, @
// =====================================================================
#[allow(dead_code)]
fn patterns() {
    let (a, b) = (1, 2);
    let _ = (a, b);

    struct P { x: i32, y: i32 }
    let p = P { x: 5, y: 6 };
    let P { x, y } = p;
    let _ = (x, y);

    let v = 3;
    match v {
        n @ 1..=5 => { let _ = n; }
        _ => {}
    }
}

// =====================================================================
// 19) ССЫЛКИ, DEREF, COERCION
// =====================================================================
#[allow(dead_code)]
fn references() {
    let s = String::from("hello");
    let r: &str = &s; // deref coercion &String -> &str
    let _ = r;
}

// =====================================================================
// 20) УМНЫЕ УКАЗАТЕЛИ: Box, Rc, Arc, RefCell
// =====================================================================
#[allow(dead_code)]
fn smart_pointers() {
    use std::rc::Rc;
    use std::sync::Arc;
    use std::cell::RefCell;

    let b = Box::new(5);
    let _ = *b;

    let r1 = Rc::new(String::from("hi"));
    let r2 = Rc::clone(&r1);
    let _ = (r1, r2);

    let a1 = Arc::new(1);
    let a2 = Arc::clone(&a1);
    let _ = (a1, a2);

    let cell = RefCell::new(10);
    *cell.borrow_mut() += 1;
    let _ = cell.borrow();
}

// =====================================================================
// 21) TRAIT OBJECTS, DYN
// =====================================================================
#[allow(dead_code)]
fn trait_objects() {
    trait Speak { fn speak(&self) -> String; }
    struct Dog;
    impl Speak for Dog { fn speak(&self) -> String { "woof".to_string() } }

    let obj: Box<dyn Speak> = Box::new(Dog);
    let _ = obj.speak();
}

// =====================================================================
// 22) ЛАЙФТАЙМЫ В СТРУКТУРАХ
// =====================================================================
#[allow(dead_code)]
struct Holder<'a> {
    name: &'a str,
}

// =====================================================================
// 23) ОПЕРАТОРЫ
// =====================================================================
#[allow(dead_code)]
fn operators() {
    let a = 5 + 2;
    let b = 5 - 2;
    let c = 5 * 2;
    let d = 5 / 2; // целочисл. деление
    let e = 5 % 2;

    let f = true && false;
    let g = true || false;
    let h = !true;

    let _ = (a, b, c, d, e, f, g, h);
}

// =====================================================================
// 24) МАКРОСЫ
// =====================================================================
#[allow(dead_code)]
fn macros() {
    println!("Hello");
    let v = vec![1, 2, 3];
    let _ = v;
}

// =====================================================================
// 25) ТЕСТЫ
// =====================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }
}

// =====================================================================
// 26) ASYNC/WAIT (минимум)
// =====================================================================
// Для async нужен runtime (tokio/async-std). Пример сигнатуры:
// async fn fetch() -> Result<(), Box<dyn std::error::Error>> { ... }

// =====================================================================
// 27) UNSAFE
// =====================================================================
#[allow(dead_code)]
unsafe fn unsafe_example(ptr: *const i32) -> i32 {
    // Нельзя разыменовывать сырые указатели без unsafe
    *ptr
}

// =====================================================================
// 28) КОНВЕРСИИ: as, From/Into, TryFrom
// =====================================================================
#[allow(dead_code)]
fn conversions() {
    let x: i32 = 10;
    let y: i64 = x as i64;

    let s = String::from("hi");
    let b = s.into_bytes(); // Into
    let _ = (y, b);
}

// =====================================================================
// 29) ПАТТЕРНЫ ПРОЕКТА: main, lib, mod.rs
// =====================================================================
// main.rs — бинарный crate
// lib.rs  — библиотечный crate
// mod.rs  — старый стиль модулей (вместо папка/имя.rs)

// =====================================================================
// 30) АТРИБУТЫ
// =====================================================================
#[allow(dead_code)]
#[deprecated(note = "use new_func instead")]
fn old_func() {}

// =====================================================================
// 31) ДОК-КОММЕНТАРИИ
// =====================================================================
/// Док-комментарий для функции
#[allow(dead_code)]
fn documented() {}

// =====================================================================
// 32) МЕЛОЧИ
// =====================================================================
#[allow(dead_code)]
fn misc() {
    // Турбо-рыба
    let v = "123".parse::<i32>().unwrap();
    let _ = v;
}
