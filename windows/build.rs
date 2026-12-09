// Embute o ícone nos executáveis do Windows.
fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/airswitch.ico");
        res.set("ProductName", "AirSwitch");
        res.set("FileDescription", "AirSwitch - troca automática do fone");
        if let Err(e) = res.compile() {
            // sem o compilador de recursos (rc.exe) o exe sai sem ícone, mas funciona
            println!("cargo:warning=ícone não embutido: {e}");
        }
    }
}
