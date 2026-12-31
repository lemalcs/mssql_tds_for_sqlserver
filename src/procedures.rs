use crate::connection::{ConnectionProperties, get_connection};
use mssql_tds::datatypes::column_values::{SqlDateTime, SqlMoney};
use mssql_tds::datatypes::sql_string::SqlString;
use mssql_tds::datatypes::sqltypes::SqlType;
use mssql_tds::message::parameters::rpc_parameters::{RpcParameter, StatusFlags};

pub async fn execute_procedure(
    connection: ConnectionProperties,
) -> Result<(), Box<dyn std::error::Error>> {
    // This closure creates an RpcParameter for a given name and value, with no status flags.
    // It will save us from repeating the same code for each parameter.
    let input = |name: &str, value: SqlType| {
        RpcParameter::new(Some(name.to_string().into()), StatusFlags::NONE, value)
    };

    // DateTime days are counted from 1900-01-01 (yyyy-mm-dd).
    let parameters = vec![
        input("@BusinessEntityID", SqlType::Int(Some(290))),
        input(
            "@JobTitle",
            SqlType::NVarchar(
                Some(SqlString::from_utf8_string(
                    "Marketing Playwright".to_string(),
                )),
                50,
            ),
        ),
        input(
            "@HireDate",
            SqlType::DateTime(Some(SqlDateTime {
                days: 43843, // means 2020-01-15 (yyyy-mm-dd)
                time: 0, // means 00:00:00.000
            })),
        ),
        input(
            "@RateChangeDate",
            SqlType::DateTime(Some(SqlDateTime {
                days: 46384, // means 2026-12-30 (yyyy-mm-dd)
                time: 0, // means 00:00:00.000
            })),
        ),

        // money is scaled by 10000 so 455000/10000 = 45.50
        input("@Rate", SqlType::Money(Some(SqlMoney::from(455000)))),
        input("@PayFrequency", SqlType::TinyInt(Some(1))),
        input("@CurrentFlag", SqlType::Bit(Some(true))),
    ];

    let mut client = get_connection(connection).await?;
    client
        .execute_stored_procedure(
            "HumanResources.uspUpdateEmployeeHireInfo".to_string(),
            None,
            Some(parameters),
            (),
        )
        .await?;

    client.close_query().await?;

    Ok(())
}
