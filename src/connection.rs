use mssql_tds::connection::client_context::ClientContext;
use mssql_tds::connection::client_context::TdsAuthenticationMethod;
use mssql_tds::connection::tds_client::TdsClient;
use mssql_tds::connection_provider::tds_connection_provider::TdsConnectionProvider;
use mssql_tds::core::EncryptionSetting;

pub struct ConnectionProperties {
    pub server_name: String,
    pub user_name: Option<String>,
    pub password: Option<String>,
    pub database: String,
    pub integrated_security: Option<bool>,
    pub encryption_mode: EncryptionSetting,
    pub trust_server_certificate: bool,
}

pub async fn connect_to_sql_server(
    connection: ConnectionProperties,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut context = ClientContext::default();
    match connection.integrated_security {
        Some(true) => {
            context.tds_authentication_method = TdsAuthenticationMethod::SSPI;
        }
        _ => {
            match connection.user_name {
                Some(user_name) => context.user_name = user_name,
                _ => return Err("User name is required for SQL Server authentication".into()),
            };
            match connection.password {
                Some(password) => context.password = password,
                _ => return Err("Password is required for SQL Server authentication".into()),
            };
        }
    }
    context.database = connection.database;
    context.encryption_options.mode = connection.encryption_mode;
    context.encryption_options.trust_server_certificate = connection.trust_server_certificate;

    let provider = TdsConnectionProvider {};
    let mut client = provider
        .create_client(context, connection.server_name.as_str(), None)
        .await?;

    println!(
        "Successfully connected to SQL Server at '{}'",
        connection.server_name
    );
    client.close_query().await?;
    Ok(())
}

pub async fn get_connection(
    connection: ConnectionProperties,
) -> Result<TdsClient, Box<dyn std::error::Error>> {
    let mut context = ClientContext::default();
    match connection.integrated_security {
        Some(true) => {
            context.tds_authentication_method = TdsAuthenticationMethod::SSPI; // use integrated security
        }
        _ => {
            match connection.user_name {
                Some(user_name) => context.user_name = user_name,
                _ => return Err("User name is required for SQL Server authentication".into()),
            };
            match connection.password {
                Some(password) => context.password = password,
                _ => return Err("Password is required for SQL Server authentication".into()),
            };
        }
    }
    context.database = connection.database;
    context.encryption_options.mode = connection.encryption_mode;
    context.encryption_options.trust_server_certificate = connection.trust_server_certificate;

    let provider = TdsConnectionProvider {};
    let client = provider
        .create_client(context, connection.server_name.as_str(), None)
        .await?;

    Ok(client)
}
