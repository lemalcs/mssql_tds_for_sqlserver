use crate::connection::{ConnectionProperties, get_connection};
use mssql_tds::connection::tds_client::ResultSet;
use mssql_tds::datatypes::column_values::{ColumnValues, SqlDateTime, SqlSmallMoney};
use mssql_tds::datatypes::decoder::DecimalParts;
use mssql_tds::datatypes::sql_string::SqlString;
use mssql_tds::datatypes::sqltypes::SqlType;
use mssql_tds::message::parameters::rpc_parameters::{RpcParameter, StatusFlags};

pub async fn get_tables(
    connection: ConnectionProperties,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut client = get_connection(connection).await?;
    client
        .execute("select name from sys.tables".into(), ())
        .await?;
    let mut tables: Vec<String> = Vec::new();
    if client.on_rows() {
        while let Some(row) = client.next_row().await? {
            match row.get(0) {
                Some(ColumnValues::String(value)) => {
                    tables.push(value.to_utf8_string());
                }
                _ => {
                    println!("Failed to get table name from row: {:?}", row);
                }
            }
        }
    }

    client.close_query().await?;

    Ok(tables)
}

pub async fn read_table(
    connection: ConnectionProperties,
    query: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = get_connection(connection).await?;
    client.execute(query.into(), ()).await?;
    if client.on_rows() {
        while let Some(row) = client.next_row().await? {
            let result_row = row
                .iter()
                .map(|column| match column {
                    ColumnValues::String(value) => value.to_utf8_string(),

                    ColumnValues::Int(value) => value.to_string(),

                    ColumnValues::Date(value) => value.get_days().to_string(),

                    ColumnValues::SmallInt(value) => value.to_string(),

                    ColumnValues::Uuid(value) => value.to_string(),

                    ColumnValues::DateTime(value) => {
                        // DateTime values are represented as a combination of days and time.
                        // The 'days' field represents the number of days since January 1, 1900,
                        // and the 'time' field represents the number of 1/300th of a second since midnight.
                        format!("Days: {} Time: {}", value.days, value.time)
                    }

                    ColumnValues::Bytes(value) => value
                        .iter()
                        .map(|b| b.to_string())
                        .collect::<Vec<_>>()
                        .join(" "),

                    ColumnValues::Null => "NULL".to_string(),

                    _ => "".to_string(),
                })
                .collect::<Vec<_>>();

            println!("{}", result_row.join("|"));
        }
    }

    client.close_query().await?;

    Ok(())
}

pub async fn insert_table(
    connection: ConnectionProperties,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut parameters: Vec<RpcParameter> = Vec::new();

    parameters.push(RpcParameter::new(
        Some("@name".into()),
        StatusFlags::NONE,
        SqlType::NVarchar(
            Some(SqlString::from_utf8_string("Wonderland".to_string())),
            50,
        ),
    ));

    // Divide the '@costrate' by 10000 to get the actual value for SmallMoney (which has a scale of 4)
    parameters.push(RpcParameter::new(
        Some("@costrate".into()),
        StatusFlags::NONE,
        SqlType::SmallMoney(Some(SqlSmallMoney::from(760_000))),
    ));

    let availability = 15.38;
    let availability_decimal = DecimalParts::from_f64(availability, 8, 2);
    if let Ok(value) = availability_decimal {
        parameters.push(RpcParameter::new(
            Some("@availability".into()),
            StatusFlags::NONE,
            SqlType::Decimal(Some(value)),
        ));
    } else {
        return Err("Failed to convert availability to DecimalParts".into());
    }

    parameters.push(RpcParameter::new(
        Some("@modifieddate".into()),
        StatusFlags::NONE,
        SqlType::DateTime(Some(SqlDateTime {
            // Days are counted from 1900-01-01, so 45960 means 2025-11-01 (yyyy-mm-dd).
            days: 45960,

            // Time is counted in 1/300th of a second, so 32 means 32/300 seconds, which is approximately 0.107 seconds.
            time: 32,
        })),
    ));

    let mut client = get_connection(connection).await?;
    client
        .execute_sp_executesql(
            r#"insert into Production.Location(Name, CostRate, Availability, ModifiedDate)
values(@name, @costrate, @availability, @modifieddate)"#
                .into(),
            parameters,
            (),
        )
        .await?;

    let result = client.get_return_values();
    result.iter().for_each(|value| {
        println!("Return value: {:?}", value);
    });

    client.close_query().await?;

    Ok(())
}
