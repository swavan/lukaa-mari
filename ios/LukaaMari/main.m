#import <UIKit/UIKit.h>

// Forward declaration of the Rust main function
extern int main_rs(int argc, char* argv[]);

@interface AppDelegate : UIResponder <UIApplicationDelegate>
@property (strong, nonatomic) UIWindow *window;
@end

@implementation AppDelegate

- (BOOL)application:(UIApplication *)application didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    // Initialize the Rust application
    main_rs(0, NULL);
    return YES;
}

- (void)applicationWillResignActive:(UIApplication *)application {
    // Handle app going to background
}

- (void)applicationDidEnterBackground:(UIApplication *)application {
    // Handle app entering background
}

- (void)applicationWillEnterForeground:(UIApplication *)application {
    // Handle app coming to foreground
}

- (void)applicationDidBecomeActive:(UIApplication *)application {
    // Handle app becoming active
}

@end

int main(int argc, char * argv[]) {
    @autoreleasepool {
        return UIApplicationMain(argc, argv, nil, NSStringFromClass([AppDelegate class]));
    }
}
