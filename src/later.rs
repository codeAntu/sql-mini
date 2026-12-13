// Parked for later — not wired into the build yet (no `mod later;` in main).
// Bring these back when you start the parser / more error cases.

enum TokenExtra {
    Start,
}

enum SqlErrorExtra {
    UnexpectedEnd,
    UnknownKeyword(String),
}

struct Query {
    select: Vec<String>,
    from: String,
    where_clause: Option<String>,
    order_by: Option<String>,
}
