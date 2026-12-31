use crate::connection::{ConnectionProperties, get_connection};
use async_trait::async_trait;
use mssql_tds::connection::bulk_copy::{BulkCopy, BulkLoadRow, ColumnMapping};
use mssql_tds::core::TdsResult;
use mssql_tds::datatypes::column_values::{ColumnValues, SqlDateTime, SqlXml};
use mssql_tds::datatypes::sql_string::SqlString;
use mssql_tds::message::bulk_load::StreamingBulkLoadWriter;
use std::time::Duration;

struct DatabaseLog {
    port_day: i32,
    post_time: u32,
    database_user: String,
    event: String,
    schema: String,
    object: String,
    tsql: String,
    xml_event: String,
}

#[async_trait]
impl BulkLoadRow for DatabaseLog {
    async fn write_to_packet(
        &self,
        writer: &mut StreamingBulkLoadWriter<'_>,
        column_index: &mut usize,
    ) -> TdsResult<()> {
        writer
            .write_column_value(
                *column_index,
                &ColumnValues::DateTime(SqlDateTime {
                    days: self.port_day,
                    time: self.post_time,
                }),
            )
            .await?;
        *column_index += 1;

        writer
            .write_column_value(
                *column_index,
                &ColumnValues::String(SqlString::from_utf8_string(self.database_user.clone())),
            )
            .await?;
        *column_index += 1;

        writer
            .write_column_value(
                *column_index,
                &ColumnValues::String(SqlString::from_utf8_string(self.event.clone())),
            )
            .await?;
        *column_index += 1;

        writer
            .write_column_value(
                *column_index,
                &ColumnValues::String(SqlString::from_utf8_string(self.schema.clone())),
            )
            .await?;
        *column_index += 1;

        writer
            .write_column_value(
                *column_index,
                &ColumnValues::String(SqlString::from_utf8_string(self.object.clone())),
            )
            .await?;
        *column_index += 1;

        writer
            .write_column_value(
                *column_index,
                &ColumnValues::String(SqlString::from_utf8_string(self.tsql.clone())),
            )
            .await?;
        *column_index += 1;

        writer
            .write_column_value(
                *column_index,
                &ColumnValues::Xml(SqlXml {
                    bytes: self
                        .xml_event
                        .clone()
                        .encode_utf16()
                        .flat_map(|c| c.to_le_bytes())
                        .collect(),
                }),
            )
            .await?;
        *column_index += 1;

        Ok(())
    }
}

pub async fn run_bulk_insert(
    connection: ConnectionProperties,
) -> Result<u64, Box<dyn std::error::Error>> {
    let mut client = get_connection(connection).await?;

    let mut bulk_insert = BulkCopy::new(&mut client, "dbo.DatabaseLog".to_string())
        .batch_size(1000)
        .timeout(Duration::from_secs(300))
        .add_column_mapping(ColumnMapping::by_ordinal(0, "PostTime".to_string()))
        .add_column_mapping(ColumnMapping::by_ordinal(1, "DatabaseUser".to_string()))
        .add_column_mapping(ColumnMapping::by_ordinal(2, "Event".to_string()))
        .add_column_mapping(ColumnMapping::by_ordinal(3, "Schema".to_string()))
        .add_column_mapping(ColumnMapping::by_ordinal(4, "Object".to_string()))
        .add_column_mapping(ColumnMapping::by_ordinal(5, "TSQL".to_string()))
        .add_column_mapping(ColumnMapping::by_ordinal(6, "XmlEvent".to_string()));

    let mut rows: Vec<DatabaseLog> = vec![];

    let number_rows = 20000;
    for i in 0..number_rows {
        let log = DatabaseLog {
            port_day: 43843 + i,
            post_time: 0,
            database_user: "me".to_string(),
            event: "SELECT".to_string(),
            schema: "dbo".to_string(),
            object: "ShoppingCartItem".to_string(),
            tsql: "select ShoppingCartID,Quantity,DateCreated from ShoppingCartItem".to_string(),
            xml_event: r#"<EVENT_INSTANCE>
            <EventType>SELECT</EventType><PostTime>2026-08-31T21:24:16.800</PostTime>
            <SPID>56</SPID><ServerName>MACHINE\MSSQL2025</ServerName>
            <LoginName>OEM\usr</LoginName>
            <UserName>dbo</UserName>
            <DatabaseName>AdventureWorks2017</DatabaseName>
            <SchemaName>dbo</SchemaName>
            <ObjectName>ErrorLog</ObjectName>
            <ObjectType>TABLE</ObjectType>
            </EVENT_INSTANCE>"#
                .to_string(),
        };
        rows.push(log);
    }

    let result = bulk_insert.write_to_server_zerocopy(rows).await?;

    Ok(result.rows_affected)
}
