use jni::objects::{JObject, JValue};
use jni::sys::{jobject, JavaVM};

/// Looks the video up in MediaStore and opens its content:// address in a player.
pub fn play(vm: *mut JavaVM, activity: jobject, path: &str) -> jni::errors::Result<bool> {
    // SAFETY: both pointers come from the running AndroidApp.
    let vm = unsafe { jni::JavaVM::from_raw(vm) }?;
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(activity) };
    let result = env.with_local_frame(24, |env| -> jni::errors::Result<bool> {
        const BASE: &str = "content://media/external/video/media";
        const PARSE: &str = "(Ljava/lang/String;)Landroid/net/Uri;";
        let base = env.new_string(BASE)?;
        let base = env.call_static_method("android/net/Uri", "parse", PARSE, &[JValue::Object(&base)])?.l()?;
        let id_name = env.new_string("_id")?;
        let columns = env.new_object_array(1, "java/lang/String", &id_name)?;
        let real = env.new_string(path.replacen("/sdcard", "/storage/emulated/0", 1))?;
        let args = env.new_object_array(1, "java/lang/String", &real)?;
        let filter = env.new_string("_data=?")?;
        let resolver = env.call_method(&activity, "getContentResolver", "()Landroid/content/ContentResolver;", &[])?.l()?;
        let cursor = env.call_method(&resolver, "query",
            "(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",
            &[JValue::Object(&base), JValue::Object(&columns), JValue::Object(&filter), JValue::Object(&args), JValue::Object(&JObject::null())])?.l()?;
        if cursor.is_null() || !env.call_method(&cursor, "moveToFirst", "()Z", &[])?.z()? {
            return Ok(false);
        }
        let id = env.call_method(&cursor, "getLong", "(I)J", &[JValue::Int(0)])?.j()?;
        env.call_method(&cursor, "close", "()V", &[])?;
        let uri = env.new_string(format!("{BASE}/{id}"))?;
        let uri = env.call_static_method("android/net/Uri", "parse", PARSE, &[JValue::Object(&uri)])?.l()?;
        let action = env.new_string("android.intent.action.VIEW")?;
        let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&action)])?;
        let mime = env.new_string("video/*")?;
        env.call_method(&intent, "setDataAndType", "(Landroid/net/Uri;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&uri), JValue::Object(&mime)])?;
        env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(1)])?;
        env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        Ok(true)
    });
    if env.exception_check()? {
        env.exception_clear()?;
    }
    result
}
