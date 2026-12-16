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

#[cfg(target_os = "android")]
mod video;

#[cfg(target_os = "android")]
pub(crate) fn play_video(path: &std::path::Path) -> bool {
    APP.get().is_some_and(|a| video::play(a.vm_as_ptr().cast(), a.activity_as_ptr().cast(), &path.to_string_lossy()).unwrap_or(false))
}
