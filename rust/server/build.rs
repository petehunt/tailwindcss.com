fn main() {
    // Only meaningful for the addon build; harmless otherwise.
    #[cfg(feature = "napi-addon")]
    napi_build::setup();
}
