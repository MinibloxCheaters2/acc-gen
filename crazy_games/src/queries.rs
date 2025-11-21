use graphql_client::GraphQLQuery;
use serde::{Deserialize, Serialize};

#[derive(GraphQLQuery, Default)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/UserData.graphql",
	response_derives = "Debug"
)]
pub struct UserData;

#[derive(GraphQLQuery)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/UpdateUserProfile.graphql",
	response_derives = "Debug"
)]
pub struct UpdateUserProfile;

#[derive(GraphQLQuery)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/RecordActivity.graphql",
	response_derives = "Debug"
)]
pub struct RecordActivity;

#[derive(GraphQLQuery)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/SendEmailVerification.graphql",
	response_derives = "Debug"
)]
pub struct SendEmailVerification;

#[derive(GraphQLQuery, Debug)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/UserToken.graphql",
	response_derives = "Debug"
)]
pub struct UserToken;
