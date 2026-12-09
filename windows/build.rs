// Embute o ícone nos executáveis do Windows.
fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/airswitch.ico");
        res.set("ProductName", "EarHop");
        res.set("FileDescription", "EarHop - troca automática do fone");
        // controles com o visual atual do Windows (botões e caixas de texto)
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
</assembly>"#,
        );
        if let Err(e) = res.compile() {
            // sem o compilador de recursos (rc.exe) o exe sai sem ícone, mas funciona
            println!("cargo:warning=ícone não embutido: {e}");
        }
    }
}
