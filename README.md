# Redis Rust Learning

Belajar menggunakan **Redis di Rust** dengan:

- `redis = 1.2.1`
- `tokio`
- `futures`

Mencakup:

- Redis Connection
- Async Commands
- String Operations
- List Operations
- Hash Operations
- Set Operations
- Sorted Set (ZSET)
- GEO Commands
- Publish / Subscribe
- Async Unit Testing

---

# Dependencies

Project menggunakan dependency berikut:

```toml
[package]
name = "redis_rust"
version = "0.1.0"
edition = "2024"

[dependencies]
futures = "0.3.32"
redis = { version = "1.2.1", features = ["tokio-comp"] }
tokio = { version = "1.52.3", features = ["full"] }
```

---

# Requirements

Install:

- Rust
- Cargo
- Redis Server

Check installation:

```bash
rustc --version
cargo --version
redis-server --version
```

---

# Running Redis

## Linux

```bash
redis-server
```

## Docker

```bash
docker run -d \
  --name redis \
  -p 6379:6379 \
  redis:latest
```

Verify:

```bash
redis-cli ping
```

Expected:

```text
PONG
```

---

# Create Redis Client

```rust
use redis::{Client, RedisError};

fn get_client() -> Result<Client, RedisError> {
    Client::open("redis://localhost:6379")
}
```

---

# Async Connection

```rust
use redis::{
    aio::MultiplexedConnection,
    Client,
    RedisError
};

async fn get_connection()
-> Result<MultiplexedConnection, RedisError>
{
    let client =
        Client::open("redis://localhost:6379")?;

    client
        .get_multiplexed_async_connection()
        .await
}
```

---

# String Commands

## SET

```rust
use redis::AsyncCommands;

let mut con =
    get_connection().await?;

let _: () =
    con.set("name", "Rahadian").await?;
```

## GET

```rust
let value: String =
    con.get("name").await?;

println!("{}", value);
```

## DELETE

```rust
let _: () =
    con.del("name").await?;
```

---

# List Commands

## RPUSH

```rust
let _: () =
    con.rpush("numbers", "100").await?;
```

## LRANGE

```rust
let values: Vec<String> =
    con.lrange("numbers", 0, -1).await?;
```

---

# Hash Commands

## HSET

```rust
let _: () =
    con.hset(
        "user:1",
        "name",
        "Rahadian"
    )
    .await?;
```

## HGET

```rust
let value: String =
    con.hget("user:1", "name").await?;
```

---

# Set Commands

## SADD

```rust
let _: () =
    con.sadd(
        "roles",
        "ADMIN"
    )
    .await?;
```

## SMEMBERS

```rust
let roles: Vec<String> =
    con.smembers("roles").await?;
```

---

# Sorted Set (ZSET)

## ZADD

```rust
let _: () =
    con.zadd(
        "leaderboard",
        "player1",
        100
    )
    .await?;
```

## ZRANGE

```rust
let players: Vec<String> =
    con.zrange(
        "leaderboard",
        0,
        -1
    )
    .await?;
```

---

# GEO Commands

## GEOADD

```rust
let _: () = con
    .geo_add(
        "geo-store",
        (
            108.5513408,
            -6.7163972,
            "Toko A"
        )
    )
    .await?;
```

## GEORADIUS

```rust
let result = con
    .geo_radius(
        "geo-store",
        108.5513408,
        -6.7163972,
        5.0,
        "km"
    )
    .await?;
```

---

# Publish / Subscribe

Redis memisahkan:

- Publisher
- Subscriber

Publisher menggunakan **normal connection**.

Subscriber menggunakan **PubSub**.

---

## Subscriber

```rust
use redis::{
    Client,
    RedisError
};

async fn subscriber()
-> Result<(), RedisError>
{
    let client =
        Client::open(
            "redis://localhost:6379"
        )?;

    let mut pubsub =
        client
            .get_async_pubsub()
            .await?;

    pubsub
        .subscribe("members")
        .await?;

    Ok(())
}
```

---

## Publisher

```rust
use redis::AsyncCommands;

let mut con =
    get_connection().await?;

let _: () = con
    .publish(
        "members",
        "hello redis"
    )
    .await?;
```

---

## Receive Message

```rust
use futures::StreamExt;

let mut stream =
    pubsub.on_message();

if let Some(msg) =
    stream.next().await
{
    let payload: String =
        msg.get_payload()?;

    println!(
        "message: {}",
        payload
    );
}
```

---

# Async Unit Test

```rust
#[cfg(test)]
mod tests {

    use redis::{
        AsyncCommands,
        RedisError
    };

    #[tokio::test]
    async fn string_test()
    -> Result<(), RedisError>
    {
        let mut con =
            get_connection().await?;

        let _: () =
            con.set(
                "hello",
                "world"
            )
            .await?;

        let value: String =
            con.get("hello")
                .await?;

        assert_eq!(
            "world",
            value
        );

        Ok(())
    }

}
```

Run test:

```bash
cargo test
```

Verbose output:

```bash
cargo test -- --nocapture
```

---

# Common Errors

## 1. FromRedisValue Error

Error:

```text
trait bound `!: FromRedisValue`
```

Wrong:

```rust
let value =
    con.get("key")
        .await?;
```

Correct:

```rust
let value: String =
    con.get("key")
        .await?;
```

---

## 2. Connection Refused

Redis server belum running.

Check:

```bash
redis-cli ping
```

---

## 3. Publish Missing on PubSub

Wrong:

```rust
pubsub.publish(...)
```

Correct:

```rust
connection.publish(...)
```

Karena `PubSub` hanya untuk subscribe mode.

---

# Run Specific Test

Single test:

```bash
cargo test publish_subscribe_test \
-- --exact --nocapture
```

All tests:

```bash
cargo test
```

---

# Learning Goals

Setelah menyelesaikan project ini Anda akan memahami:

- Async Rust
- Redis Commands
- Redis PubSub
- Multiplexed Connection
- Tokio Runtime
- Async Testing
- Error Handling pada Rust

Happy Coding 🚀
