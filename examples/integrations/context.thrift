namespace py smavgs_rpc

service ProjectContext {
  string scan(1: i32 budget),
  string search(1: string query),
  string expand(1: string path, 2: string sha256)
}
