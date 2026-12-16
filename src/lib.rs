mod gallery;
pub use gallery::MiniShell;
use eframe::egui;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let _ = request_storage_permissions(&app);

    let _ = APP.set(app.clone());
    let data_dir = app.internal_data_path();

    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Ali 150",
        options,
        Box::new(|cc| {
            gallery::extras::fonts(&cc.egui_ctx);
            Ok(Box::new(MiniShell::new(data_dir)))
        }),
    );
}

/// Asks the user for media access; without it the file explorer is empty.
#[cfg(target_os = "android")]
fn request_storage_permissions(
    app: &winit::platform::android::activity::AndroidApp,
) -> jni::errors::Result<()> {
    use jni::objects::{JObject, JValue};

    // SAFETY: both pointers come from the running AndroidApp and stay valid here.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    let sdk = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
        .i()?;
    let names: &[&str] = if sdk >= 33 {
        &[
            "android.permission.READ_MEDIA_IMAGES",
            "android.permission.READ_MEDIA_VIDEO",
        ]
    } else {
        &["android.permission.READ_EXTERNAL_STORAGE"]
    };

    let empty = env.new_string("")?;
    let array = env.new_object_array(names.len() as i32, "java/lang/String", &empty)?;
    for (i, name) in names.iter().enumerate() {
        let value = env.new_string(name)?;
        env.set_object_array_element(&array, i as i32, &value)?;
    }
    env.call_method(
        &activity,
        "requestPermissions",
        "([Ljava/lang/String;I)V",
        &[JValue::Object(&array), JValue::Int(1)],
    )?;
    Ok(())
}


#[cfg(target_os = "android")]
static APP: std::sync::OnceLock<winit::platform::android::activity::AndroidApp> = std::sync::OnceLock::new();

/// Opens the video in the phone's own player.
#[cfg(target_os = "android")]
pub(crate) fn play_video(path: &std::path::Path) -> jni::errors::Result<()> {
    use jni::objects::{JObject, JValue};
    let Some(app) = APP.get() else { return Ok(()) };
    // SAFETY: both pointers come from the running AndroidApp.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    // Allow handing a file:// address to another app.
    let builder = env.new_object("android/os/StrictMode$VmPolicy$Builder", "()V", &[])?;
    let policy = env.call_method(&builder, "build", "()Landroid/os/StrictMode$VmPolicy;", &[])?.l()?;
    env.call_static_method("android/os/StrictMode", "setVmPolicy", "(Landroid/os/StrictMode$VmPolicy;)V", &[JValue::Object(&policy)])?;

    let text = env.new_string(format!("file://{}", path.to_string_lossy().replace('%', "%25").replace('#', "%23").replace('?', "%3F")))?;
    let uri = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&text)])?.l()?;
    let action = env.new_string("android.intent.action.VIEW")?;
    let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
    let mime = env.new_string("video/*")?;
    env.call_method(&intent, "setDataAndType", "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&uri), JValue::Object(&mime)])?;
    let result = env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)]);
    if result.is_err() {
        env.exception_clear()?;
    }
    Ok(())
}
