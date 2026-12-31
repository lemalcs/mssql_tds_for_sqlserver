mod bulk_insert;
mod connection;
mod procedures;
mod tables;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bulk_insert::run_bulk_insert;
    use crate::connection::{ConnectionProperties, connect_to_sql_server};
    use crate::procedures::execute_procedure;
    use crate::tables::{insert_table, read_table};

    #[tokio::test]
    async fn test_connection_to_sql_server_by_instance_name() {
        let connection_properties = ConnectionProperties {
            server_name: "tcp:localhost\\sql2025ed".to_string(),
            integrated_security: Some(false),
            user_name: Some(
                std::env::var("DB_USER").expect("DB_USER environment variable not set"),
            ),
            password: Some(std::env::var("DB_PASS").expect("DB_PASS environment variable not set")),
            database: "AdventureWorks2025".to_string(),
            encryption_mode: mssql_tds::core::EncryptionSetting::On,
            trust_server_certificate: true,
        };

        let result = connect_to_sql_server(connection_properties).await;
        dbg!("Connection result: {:?}", &result);

        assert_eq!(result.is_ok(), true);
    }

    #[tokio::test]
    async fn test_connection_to_sql_server_by_port() {
        let connection_properties = ConnectionProperties {
            server_name: "tcp:localhost,14331".to_string(),
            integrated_security: Some(true),
            user_name: None,
            password: None,
            database: "AdventureWorks2017".to_string(),
            encryption_mode: mssql_tds::core::EncryptionSetting::On,
            trust_server_certificate: true,
        };

        let result = connect_to_sql_server(connection_properties).await;
        dbg!("Connection result: {:?}", &result);

        assert_eq!(result.is_ok(), true);
    }

    #[tokio::test]
    async fn test_get_tables() {
        let connection_properties = ConnectionProperties {
            server_name: "tcp:localhost,14331".to_string(),
            integrated_security: Some(true),
            user_name: None,
            password: None,
            database: "AdventureWorks2017".to_string(),
            encryption_mode: mssql_tds::core::EncryptionSetting::On,
            trust_server_certificate: true,
        };

        let result = tables::get_tables(connection_properties).await;
        dbg!("Tables result: {:?}", &result);

        assert_eq!(result.is_ok(), true);
    }

    #[tokio::test]
    async fn test_read_table() {
        let connection_properties = ConnectionProperties {
            server_name: "tcp:localhost,14331".to_string(),
            integrated_security: Some(true),
            user_name: None,
            password: None,
            database: "AdventureWorks2017".to_string(),
            encryption_mode: mssql_tds::core::EncryptionSetting::On,
            trust_server_certificate: true,
        };

        let result = read_table(
            connection_properties,
            "select top 10 * from HumanResources.Employee".to_string(),
        )
        .await;
        dbg!("Read table result: {:?}", &result);

        assert_eq!(result.is_ok(), true);
    }

    #[tokio::test]
    async fn test_insert_table() {
        let connection_properties = ConnectionProperties {
            server_name: "tcp:localhost,14331".to_string(),
            integrated_security: Some(true),
            user_name: None,
            password: None,
            database: "AdventureWorks2017".to_string(),
            encryption_mode: mssql_tds::core::EncryptionSetting::On,
            trust_server_certificate: true,
        };

        let result = insert_table(connection_properties).await;
        dbg!("Read table result: {:?}", &result);

        assert_eq!(result.is_ok(), true);
    }

    #[tokio::test]
    async fn test_execute_procedure() {
        let connection_properties = ConnectionProperties {
            server_name: "tcp:localhost,14331".to_string(),
            integrated_security: Some(true),
            user_name: None,
            password: None,
            database: "AdventureWorks2017".to_string(),
            encryption_mode: mssql_tds::core::EncryptionSetting::On,
            trust_server_certificate: true,
        };

        let result = execute_procedure(connection_properties).await;
        dbg!("Execution result: {:?}", &result);

        assert_eq!(result.is_ok(), true);
    }

    #[tokio::test]
    async fn test_run_bulk_insert() {
        let connection_properties = ConnectionProperties {
            server_name: "tcp:localhost,14331".to_string(),
            integrated_security: Some(true),
            user_name: None,
            password: None,
            database: "AdventureWorks2017".to_string(),
            encryption_mode: mssql_tds::core::EncryptionSetting::On,
            trust_server_certificate: true,
        };

        let result = run_bulk_insert(connection_properties).await;
        dbg!("Execution result: {:?}", &result);

        assert_eq!(result.unwrap(), 20000);
    }
}
