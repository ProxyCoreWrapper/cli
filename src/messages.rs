use tonic::Status;

pub fn format_status(status: &Status) -> String {
    format!("{:?} {}", status.code(), status.message())
}
