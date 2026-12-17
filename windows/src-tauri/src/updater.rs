use crate::models::UpdateState;

// Fork BloosomNet: upstream auto-update removed. No network check, no installer download.
pub async fn fetch_latest_github_release(current_version: &str) -> UpdateState {
  let mut state = UpdateState::initial(current_version);
  state.message = Some("Update otomatis dinonaktifkan di fork ini".to_string());
  state
}

pub async fn download_and_launch_windows_installer<F>(
  _download_url: &str,
  _expected_size: Option<i64>,
  _on_progress: F,
) -> Result<(), String>
where
  F: Fn(f64, String) + Send + Sync + 'static,
{
  Err("Update otomatis dinonaktifkan di fork ini".to_string())
}
