fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Sound Dashboard");
        res.set("FileDescription", "Mezclador y enrutador de audio nativo para Windows 11");
        if let Err(e) = res.compile() {
            println!("cargo:warning=No se pudo embeber el ícono .ico: {e}");
        }
    }
}
