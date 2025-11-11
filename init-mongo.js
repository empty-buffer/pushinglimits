// Create a user for the application
db = db.getSiblingDB("myapp");

// Create a user with read and write permissions
db.createUser({
  user: "appuser",
  pwd: "apppassword",
  roles: [
    {
      role: "readWrite",
      db: "myapp",
    },
  ],
});

// Create indexes for better performance
db.items.createIndex({ name: 1 });
db.items.createIndex({ category: 1 });

print("Application user created successfully");
