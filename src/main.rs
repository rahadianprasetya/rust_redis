fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, num::NonZero, time::Duration, vec};

    use futures::StreamExt;
    use redis::{
        AsyncCommands, Client, Commands, RedisError, Value,
        aio::MultiplexedConnection,
        geo::RadiusOptions,
        streams::{StreamReadOptions, StreamReadReply},
    };

    static REDIS_KEY: &str = "linux:metadata:connection";
    static LIST_KEY: &str = "linux:metadata:list";
    static HASH_KEY: &str = "linux:metadata:user";
    static GEO_POINT_KEY: &str = "linux:metadata:geo_point";

    #[test]
    fn connection_test() {
        let mut client = Client::open("redis://localhost:6379/").unwrap();

        let _: () = client.set(REDIS_KEY, "ON").unwrap();

        match client.get::<_, String>(REDIS_KEY) {
            Ok(value) => println!("Data: {}", value),
            Err(error) => println!("Redis Error: {}", error),
        }
    }

    async fn get_client() -> Result<MultiplexedConnection, RedisError> {
        let client = Client::open("redis://localhost:6379/")?;
        client.get_multiplexed_async_connection().await
    }

    #[tokio::test]
    async fn async_connection_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;
        let _: () = con.set(REDIS_KEY, "ON").await?;
        let value: String = con.get(REDIS_KEY).await?;

        println!("{}", value);
        Ok(())
    }

    #[tokio::test]
    async fn async_expired_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.set_ex(REDIS_KEY, "ON", 2).await?;

        let value: String = con.get(REDIS_KEY).await?;

        println!("{}", value);

        tokio::time::sleep(Duration::from_secs(5)).await;

        let value: Result<String, RedisError> = con.get(REDIS_KEY).await;

        assert_eq!(true, value.is_err());

        Ok(())
    }

    #[tokio::test]
    async fn async_list_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;
        let _: () = con.del(LIST_KEY).await?;
        let _: () = con.rpush(LIST_KEY, "1100").await?;
        let _: () = con.rpush(LIST_KEY, "0110").await?;
        let _: () = con.rpush(LIST_KEY, "0011").await?;
        let _: () = con.rpush(LIST_KEY, "1001").await?;

        let len: i32 = con.llen(LIST_KEY).await?;

        assert_eq!(4, len);

        let binners: Vec<String> = con.lrange(LIST_KEY, 0, -1).await?;
        assert_eq!(vec!["1100", "0110", "0011", "1001"], binners);

        let binner: Vec<String> = con.lpop(LIST_KEY, NonZero::new(1)).await?;
        assert_eq!(vec!["1100"], binner);

        let binner: Vec<String> = con.lpop(LIST_KEY, NonZero::new(1)).await?;
        assert_eq!(vec!["0110"], binner);

        let binner: Vec<String> = con.lpop(LIST_KEY, NonZero::new(1)).await?;
        assert_eq!(vec!["0011"], binner);

        let binner: Vec<String> = con.lpop(LIST_KEY, NonZero::new(1)).await?;
        assert_eq!(vec!["1001"], binner);

        Ok(())
    }

    #[tokio::test]
    async fn async_set_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;
        let _: () = con.del(LIST_KEY).await?;
        let _: () = con.sadd(LIST_KEY, "1100").await?;
        let _: () = con.sadd(LIST_KEY, "1100").await?;
        let _: () = con.sadd(LIST_KEY, "0110").await?;
        let _: () = con.sadd(LIST_KEY, "0110").await?;

        let len: i32 = con.scard(LIST_KEY).await?;

        assert_eq!(2, len);

        let binners: Vec<String> = con.smembers(LIST_KEY).await?;
        assert_eq!(vec!["1100", "0110"], binners);

        Ok(())
    }

    #[tokio::test]
    async fn async_sorted_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;
        let _: () = con.del(LIST_KEY).await?;
        let _: () = con.zadd(LIST_KEY, "1100", 100).await?;
        let _: () = con.zadd(LIST_KEY, "0110", 85).await?;

        let len: i32 = con.zcard(LIST_KEY).await?;

        assert_eq!(2, len);

        let binners: Vec<String> = con.zrange(LIST_KEY, 0, -1).await?;
        assert_eq!(vec!["0110", "1100"], binners);

        Ok(())
    }

    #[tokio::test]
    async fn async_hash_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;
        let _: () = con.del(HASH_KEY).await?;
        let _: () = con.hset(HASH_KEY, "id", "1").await?;
        let _: () = con.hset(HASH_KEY, "name", "mr x").await?;

        let user: HashMap<String, String> = con.hgetall(HASH_KEY).await?;

        assert_eq!("1", user.get("id").unwrap());
        assert_eq!("mr x", user.get("name").unwrap());

        Ok(())
    }

    #[tokio::test]
    async fn async_geopoint_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del(GEO_POINT_KEY).await?;

        let _: () = con
            .geo_add(GEO_POINT_KEY, (108.5513408, -6.7163972, "Toko A"))
            .await?;

        let _: () = con
            .geo_add(GEO_POINT_KEY, (108.5517394, -6.7131105, "Toko B"))
            .await?;

        let distance: f64 = con
            .geo_dist(
                GEO_POINT_KEY,
                "Toko A",
                "Toko B",
                redis::geo::Unit::Kilometers,
            )
            .await?;

        assert_eq!(0.368, distance);

        let result: Vec<String> = con
            .geo_radius(
                GEO_POINT_KEY,
                108.5415449,
                -6.7317353,
                5.0,
                redis::geo::Unit::Kilometers,
                RadiusOptions::default(),
            )
            .await?;

        assert_eq!(vec!["Toko A", "Toko B"], result);

        Ok(())
    }

    #[tokio::test]
    async fn hyper_log_log_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del("VISITOR").await?;
        let _: () = con.pfadd("VISITOR", ("A", "B", "C")).await?;
        let _: () = con.pfadd("VISITOR", ("X", "Y", "Z")).await?;
        let _: () = con.pfadd("VISITOR", ("X", "B", "C")).await?;

        let total: i32 = con.pfcount("VISITOR").await?;
        assert_eq!(6, total);
        Ok(())
    }

    #[tokio::test]
    async fn pipeline_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        redis::pipe()
            .set_ex("name", "Mr X", 2)
            .set_ex("address", "Jakarta Indonesia", 2)
            .exec_async(&mut con)
            .await?;

        let name: String = con.get("name").await?;
        assert_eq!("Mr X", name);

        let address: String = con.get("address").await?;
        assert_eq!("Jakarta Indonesia", address);

        Ok(())
    }

    #[tokio::test]
    async fn atomic_pipeline_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        redis::pipe()
            .atomic()
            .set_ex("name", "Mr X", 2)
            .set_ex("address", "Jakarta Indonesia", 2)
            .exec_async(&mut con)
            .await?;

        let name: String = con.get("name").await?;
        assert_eq!("Mr X", name);

        let address: String = con.get("address").await?;
        assert_eq!("Jakarta Indonesia", address);

        Ok(())
    }

    #[tokio::test]
    async fn publish_stream_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        for i in 0..10 {
            let mut map: HashMap<&str, String> = HashMap::new();

            map.insert("name", format!("Mr X {}", i));
            map.insert("address", "Jakarta Indonesia".to_string());

            let _: () = con.xadd_map("members", "*", &map).await?;
        }
        Ok(())
    }

    #[tokio::test]
    async fn consumer_stream_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.xgroup_create("members", "group-1", "0").await?;
        let _: () = con
            .xgroup_createconsumer("members", "group-1", "consumer-1")
            .await?;
        let _: () = con
            .xgroup_createconsumer("members", "group-1", "consumer-2")
            .await?;

        Ok(())
    }

    #[tokio::test]
    async fn get_stream_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let setting = StreamReadOptions::default()
            .group("group-1", "consumer-1")
            .count(9)
            .block(3000);
        let result: StreamReadReply = con.xread_options(&["members"], &[">"], &setting).await?;

        for key in result.keys {
            for item in key.ids {
                let map: HashMap<String, Value> = item.map;

                let name: String = match map.get("name").unwrap() {
                    Value::BulkString(val) => String::from_utf8_lossy(val).to_string(),
                    _ => "".to_string(),
                };

                let address: String = match map.get("address").unwrap() {
                    Value::BulkString(val) => String::from_utf8_lossy(val).to_string(),
                    _ => "".to_string(),
                };

                println!("{:?}", name);
                println!("{:?}", address);
            }
        }

        Ok(())
    }

    #[tokio::test]
    async fn subscribe_test() -> Result<(), RedisError> {
        let client = Client::open("redis://localhost:6379")?;
        let mut pubsub = client.get_async_pubsub().await?;

        let _: () = pubsub.subscribe("members").await?;
        let mut pubsub_stream = pubsub.on_message();

        let message: String = pubsub_stream.next().await.unwrap().get_payload()?;
        println!("{:?}", message);

        Ok(())
    }

    #[tokio::test]
    async fn publish_subscribe_test() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.publish("members", "Hello pubsub").await?;
        Ok(())
    }
}
