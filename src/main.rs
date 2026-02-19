fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, num::NonZero, time::Duration, vec};

    use futures::StreamExt;
    use redis::{
        AsyncCommands, Client, Commands, RedisError, Value,
        aio::{MultiplexedConnection, PubSub},
        geo::{RadiusOptions, Unit},
        streams::{StreamReadOptions, StreamReadReply},
    };
    use tokio::time::sleep;

    async fn get_client() -> Result<MultiplexedConnection, RedisError> {
        let client = Client::open("redis://localhost:6379")?;
        client.get_multiplexed_async_connection().await
    }

    // ! Chapter ? : Connect Sync

    #[test]
    fn test_connection() {
        let mut client = Client::open("redis://localhost:6379").unwrap();
        let _: () = client.set("name", "Ibrohim").unwrap();
        let value: String = client.get("name").unwrap();

        println!("{}", value);
    }

    // ! Chapter ? : Connect Async

    #[tokio::test]
    async fn test_async_connection() -> Result<(), RedisError> {
        let mut con = get_client().await?;
        let _: () = con.set("name", "Ibrohim").await?;
        let value: String = con.get("name").await?;
        println!("{}", value);
        Ok(())
    }

    // ! Chapter ? : String

    #[tokio::test]
    async fn test_string() -> Result<(), RedisError> {
        let mut con = get_client().await?;
        let _: () = con.set_ex("name", "Ibrohim", 2).await?;
        let value: String = con.get("name").await?;
        println!("{}", value);

        sleep(Duration::from_secs(3)).await;

        let value: Result<String, RedisError> = con.get("name").await;
        assert_eq!(true, value.is_err());

        Ok(())
    }

    // ! Chapter ? : List

    #[tokio::test]
    async fn test_list() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del("names").await?;
        let _: () = con.rpush("names", "Ibrohim").await?;
        let _: () = con.rpush("names", "Sairony").await?;
        let _: () = con.rpush("names", "Hendra").await?;

        let len: i32 = con.llen("names").await?;
        assert_eq!(3, len);

        let names: Vec<String> = con.lrange("names", 0, -1).await?;
        assert_eq!(names, vec!["Ibrohim", "Sairony", "Hendra"]);

        let names: Vec<String> = con.lpop("names", NonZero::new(1)).await?;
        assert_eq!(names, vec!["Ibrohim"]);

        let names: Vec<String> = con.lpop("names", NonZero::new(1)).await?;
        assert_eq!(names, vec!["Sairony"]);

        let names: Vec<String> = con.lpop("names", NonZero::new(1)).await?;
        assert_eq!(names, vec!["Hendra"]);

        Ok(())
    }

    // ! Chapter ? : Set

    #[tokio::test]
    async fn test_set() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del("names").await?;
        let _: () = con.sadd("names", "Ibrohim").await?;
        let _: () = con.sadd("names", "Ibrohim").await?;
        let _: () = con.sadd("names", "Sairony").await?;
        let _: () = con.sadd("names", "Sairony").await?;

        let len: i32 = con.scard("names").await?;
        assert_eq!(2, len);

        let names: Vec<String> = con.smembers("names").await?;
        assert_eq!(names, vec!["Ibrohim", "Sairony"]);

        let _: () = con.srem("names", "Ibrohim").await?;

        let names: Vec<String> = con.smembers("names").await?;
        assert_eq!(names, vec!["Sairony"]);

        Ok(())
    }

    // ! Chapter ? : Sorted Set

    #[tokio::test]
    async fn test_sorted_set() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del("names").await?;
        let _: () = con.zadd("names", "Ibrohim", 100).await?;
        let _: () = con.zadd("names", "Sairony", 90).await?;
        let _: () = con.zadd("names", "Sairony", 90).await?;
        let _: () = con.zadd("names", "Hendra", 95).await?;

        let len: i32 = con.zcard("names").await?;
        assert_eq!(3, len);

        let names: Vec<String> = con.zrange("names", 0, -1).await?;
        assert_eq!(names, vec!["Sairony", "Hendra", "Ibrohim"]);

        let _: () = con.zrem("names", "Ibrohim").await?;

        let names: Vec<String> = con.zrange("names", 0, -1).await?;
        assert_eq!(names, vec!["Sairony", "Hendra"]);

        Ok(())
    }

    // ! Chapter ? : Hash

    #[tokio::test]
    async fn test_hash() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del("user:1").await?;
        let _: () = con.hset("user:1", "id", 1).await?;
        let _: () = con.hset("user:1", "name", "Ibrohim").await?;
        let _: () = con.hset("user:1", "email", "ibrohim@gmail.com").await?;

        let user: HashMap<String, String> = con.hgetall("user:1").await?;

        assert_eq!("1", user.get("id").unwrap());
        assert_eq!("Ibrohim", user.get("name").unwrap());
        assert_eq!("ibrohim@gmail.com", user.get("email").unwrap());

        Ok(())
    }

    // ! Chatper ? : Geo Point
    #[tokio::test]
    async fn test_geo_point() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del("sellers").await?;
        let _: () = con
            .geo_add("sellers", (106.822702, -6.177590, "Toko A"))
            .await?;

        let _: () = con
            .geo_add("sellers", (106.820889, -6.174964, "Toko B"))
            .await?;

        let distance: f64 = con
            .geo_dist("sellers", "Toko A", "Toko B", Unit::Kilometers)
            .await?;

        assert_eq!(0.3543, distance);

        let result: Vec<String> = con
            .geo_radius(
                "sellers",
                106.821825,
                -6.175105,
                5.0,
                Unit::Kilometers,
                RadiusOptions::default(),
            )
            .await?;

        assert_eq!(vec!["Toko A", "Toko B"], result);

        Ok(())
    }

    // ! Chapter ? : Hyper log log

    #[tokio::test]
    async fn test_hyper_log_log() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.del("visitors").await?;
        let _: () = con.pfadd("visitor", ("ibrohim", "joko", "budi")).await?;
        let _: () = con.pfadd("visitor", ("saad", "ibrohim", "ahmad")).await?;
        let _: () = con.pfadd("visitor", ("yusuf", "budi", "joko")).await?;

        let total: i32 = con.pfcount("visitor").await?;
        assert_eq!(6, total);

        Ok(())
    }

    // ! Chapter ? : pipeline

    #[tokio::test]
    async fn test_pipe() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        redis::pipe()
            .set_ex("name", "Ibrohim", 2)
            .set_ex("address", "Indonesia", 3)
            .exec_async(&mut con)
            .await?;

        let name: String = con.get("name").await?;
        assert_eq!("Ibrohim", name);

        let address: String = con.get("address").await?;
        assert_eq!("Indonesia", address);

        Ok(())
    }

    // ! Chapter ? : Transaction
    // Hanya perlu ditambah .atomic()

    #[tokio::test]
    async fn test_transaction() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        redis::pipe()
            .atomic()
            .set_ex("name", "Ibrohim", 2)
            .set_ex("address", "Indonesia", 3)
            .exec_async(&mut con)
            .await?;

        let name: String = con.get("name").await?;
        assert_eq!("Ibrohim", name);

        let address: String = con.get("address").await?;
        assert_eq!("Indonesia", address);

        Ok(())
    }

    // ! Chapter ? : Streams

    #[tokio::test]
    async fn test_publish_stream() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        for i in 0..10 {
            let mut map: HashMap<&str, String> = HashMap::new();
            map.insert("name", format!("Ibrohim {}", i));
            map.insert("address", "Indonesia".to_string());
            let _: () = con.xadd_map("members", "*", &map).await?;
        }

        Ok(())
    }

    #[tokio::test]
    async fn test_create_consumer() -> Result<(), RedisError> {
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

    // utility to pull a UTF-8 string out of a stream entry map
    fn map_get_string(map: &HashMap<String, Value>, key: &str) -> Result<String, RedisError> {
        match map.get(key) {
            Some(Value::BulkString(bytes)) => String::from_utf8(bytes.clone()).map_err(|e| {
                RedisError::from((
                    redis::ErrorKind::UnexpectedReturnType,
                    "invalid utf8",
                    format!("{}: {}", key, e),
                ))
            }),
            Some(_) => Err(RedisError::from((
                redis::ErrorKind::UnexpectedReturnType,
                "unexpected value type",
                key.to_string(),
            ))),
            None => Err(RedisError::from((
                redis::ErrorKind::UnexpectedReturnType,
                "missing field",
                key.to_string(),
            ))),
        }
    }

    #[tokio::test]
    async fn test_read_consumer() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let setting = StreamReadOptions::default()
            .group("group-1", "consumer-1")
            .count(5)
            .block(3000);

        let result: StreamReadReply = con.xread_options(&["members"], &[">"], &setting).await?;

        for keys in result.keys {
            for item in keys.ids {
                let map: HashMap<String, Value> = item.map;
                let name = map_get_string(&map, "name")?;
                let address = map_get_string(&map, "address")?;

                println!("{}", name);
                println!("{}", address);
            }
        }

        Ok(())
    }

    // ! Chapter ? : Pubsub

    async fn get_pubsub() -> Result<PubSub, RedisError> {
        let client = Client::open("redis://localhost:6379")?;
        client.get_async_pubsub().await
    }

    #[tokio::test]
    async fn test_pubsub_subscribe() -> Result<(), RedisError> {
        let mut pubsub = get_pubsub().await?;

        let _: () = pubsub.subscribe("members").await?;
        let mut pubsub_stream = pubsub.on_message();

        let message: String = pubsub_stream.next().await.unwrap().get_payload()?;
        println!("{}", message);

        Ok(())
    }

    #[tokio::test]
    async fn test_pubsub_publish() -> Result<(), RedisError> {
        let mut con = get_client().await?;

        let _: () = con.publish("members", "Ibrohim").await?;

        Ok(())
    }
}
