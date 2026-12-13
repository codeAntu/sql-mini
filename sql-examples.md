# SQL Mini — example queries

Simple SELECT queries you can aim for. Keywords are written in **UPPERCASE** (like your tokenizer expects).

---

## Parts of a query (quick)

| Part | Meaning |
|------|---------|
| `SELECT` | which columns to return |
| `FROM` | which table |
| `WHERE` | filter rows (optional) |
| `ORDER BY` | sort rows (optional) |

Shape:

```text
SELECT columns FROM table [WHERE condition] [ORDER BY column]
```

---

## 1. All columns from a table

```sql
SELECT * FROM user
```

---

## 2. Specific columns

```sql
SELECT name, age FROM user
```

```sql
SELECT id, name, email FROM user
```

---

## 3. Filter with WHERE

### Greater than

```sql
SELECT name, age FROM user WHERE age > 30
```

### Less than

```sql
SELECT name, age FROM user WHERE age < 18
```

### Equal

```sql
SELECT name, age FROM user WHERE age = 25
```

### Not equal

```sql
SELECT name, age FROM user WHERE age != 0
```

### String equal

```sql
SELECT name, age FROM user WHERE name = 'Ada'
```

```sql
SELECT id, email FROM user WHERE email = 'ada@example.com'
```

### String not equal

```sql
SELECT name, age FROM user WHERE name != 'guest'
```

```sql
SELECT title, price FROM product WHERE title != 'draft'
```

---

## 4. Sort with ORDER BY

```sql
SELECT name, age FROM user ORDER BY age
```

```sql
SELECT name, age FROM user ORDER BY name
```

---

## 5. WHERE + ORDER BY together

```sql
SELECT name, age FROM user WHERE age > 30 ORDER BY age
```

```sql
SELECT name, age FROM user WHERE age < 50 ORDER BY name
```

```sql
SELECT id, name FROM user WHERE id = 1 ORDER BY name
```

```sql
SELECT name, age FROM user WHERE name = 'Ada' ORDER BY age
```

```sql
SELECT title, price FROM product WHERE title != 'draft' ORDER BY price
```

---

## 6. More practice queries (same shape)

```sql
SELECT title, price FROM product WHERE price > 100
```

```sql
SELECT title, price FROM product WHERE price < 50 ORDER BY price
```

```sql
SELECT name FROM city WHERE population > 1000000 ORDER BY name
```

```sql
SELECT id, score FROM exam WHERE score != 0 ORDER BY score
```

```sql
SELECT name, city FROM user WHERE city = 'London'
```

```sql
SELECT title FROM product WHERE title = 'Notebook' ORDER BY title
```

```sql
SELECT name FROM city WHERE name != 'Unknown' ORDER BY name
```

---

## Cheatsheet — operators

| Operator | Meaning | Works with |
|----------|---------|------------|
| `>` | greater than | numbers |
| `<` | less than | numbers |
| `=` | equal | numbers and strings |
| `!=` | not equal | numbers and strings |

**Values:** numbers are bare (`30`), strings use single quotes (`'Ada'`).

---

## Not covered yet (ignore for now)

Things real SQL has, but you can skip until later:

- `AND` / `OR` in WHERE
- `ASC` / `DESC` after ORDER BY
- `INSERT` / `UPDATE` / `DELETE`
- `JOIN`, `GROUP BY`, `LIMIT`

Start with the examples above; expand the language only when you need it.
