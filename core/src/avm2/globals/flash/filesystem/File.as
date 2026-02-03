package flash.filesystem {
    import flash.net.FileReference;

    [Ruffle(InstanceAllocator)]
    [API("661")]
    public class File extends FileReference {
        public function File(path:String = null) {
            this.file_constructor(path);
        }

        private native function file_constructor(path:String):void;

        public static native function get applicationDirectory():File;

        public static native function get applicationStorageDirectory():File;

        public static native function get documentsDirectory():File;

        public static native function get userDirectory():File;

        public static native function get desktopDirectory():File;

        public static native function get separator():String;

        public native function resolvePath(path:String):File;

        public native function get exists():Boolean;

        public native function get isDirectory():Boolean;

        public native function get nativePath():String;

        public native function get url():String;

        public native function canonicalize():void;

        public native function createDirectory():void;

        public native function deleteDirectory(deleteDirectoryContents:Boolean = false):void;

        public native function deleteFile():void;

        public native function getDirectoryListing():Array;

        public native function moveTo(newLocation:FileReference, overwrite:Boolean = false):void;

        public native function copyTo(newLocation:FileReference, overwrite:Boolean = false):void;
    }
}
