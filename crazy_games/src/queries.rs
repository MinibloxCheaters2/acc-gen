use graphql_client::GraphQLQuery;


#[derive(GraphQLQuery, Default)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/UserData.graphql"
)]
pub struct UserData;

#[derive(GraphQLQuery)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/UpdateUserProfile.graphql"
)]
pub struct UpdateUserProfile;

#[derive(GraphQLQuery)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/RecordActivity.graphql"
)]
pub struct RecordActivity;

#[derive(GraphQLQuery)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/SendEmailVerification.graphql"
)]
pub struct SendEmailVerification;

#[derive(GraphQLQuery)]
#[graphql(
	schema_path = "queries/schema.graphql",
	query_path = "queries/UserToken.graphql"
)]
pub struct UserToken;
