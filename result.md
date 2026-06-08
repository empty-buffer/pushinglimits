624k In Records Mongodb
```json
{
    {
        "key": "id",
        "operator": "$like",
        "value": "TRACKER-25"
    },{
        "key": "fields.id",
        "operator": "$eq",
        "value": "981129c9-c9e8-4fc7-8f9f-78d619cd6af8",
        "sub": {
            "key": "value",
            "operator": "$nempty",
            "value": "e0519248-bf76-4d9e-86ab-7fb9eb398fe0"
        }
    }
}
```
=== Test Results ===
Request Per Second: 5
Concurrent Requests: 1
Duration: 10 seconds
Total Requests: 10
Successful Requests: 10
Failed Requests: 0
Success Rate: 100.00%
Throughput: 1.00 req/s
Average Duration: 0.9229s
Min Duration: 0.8915s
Max Duration: 0.9573s
Start Time: 2026-06-08T09:25:14.388527637+00:00
End Time: 2026-06-08T09:25:25.460293375+00:00

=== Test Results ===
Request Per Second: 5
Concurrent Requests: 2
Duration: 10 seconds
Total Requests: 12
Successful Requests: 12
Failed Requests: 0
Success Rate: 100.00%
Throughput: 1.20 req/s
Average Duration: 1.9432s
Min Duration: 1.7426s
Max Duration: 2.1419s
Start Time: 2026-06-08T09:24:14.373374349+00:00
End Time: 2026-06-08T09:24:27.104798201+00:00


=== Test Results ===
Request Per Second: 5
Concurrent Requests: 5
Duration: 10 seconds
Total Requests: 15
Successful Requests: 15
Failed Requests: 0
Success Rate: 100.00%
Throughput: 1.50 req/s
Average Duration: 5.0377s
Min Duration: 1.7617s
Max Duration: 6.4964s
Start Time: 2026-06-08T09:26:43.878551610+00:00
End Time: 2026-06-08T09:27:00.359159458+00:00


```json
{
    {
        "key": "id",
        "operator": "$eq",
        "value": "TRACKER-25"
    },{
        "key": "fields.id",
        "operator": "$eq",
        "value": "981129c9-c9e8-4fc7-8f9f-78d619cd6af8",
        "sub": {
            "key": "value",
            "operator": "$nempty",
            "value": "e0519248-bf76-4d9e-86ab-7fb9eb398fe0"
        }
    }
}
```
=== Test Results ===
Configuration: 20 Request Per Second for 10 seconds with 5 concurrent requests
Request Per Second: 20
Concurrent Requests: 5
Duration: 10 seconds
Total Requests: 20
Successful Requests: 20
Failed Requests: 0
Success Rate: 100.00%
Throughput: 2.00 req/s
Average Duration: 3.9612s
Min Duration: 3.4043s
Max Duration: 4.2791s
Start Time: 2026-06-08T09:48:02.367098356+00:00
End Time: 2026-06-08T09:48:18.759691313+00:00



```json
{
    {
        "key": "id",
        "operator": "$eq",
        "value": "TRACKER-25"
    }
}
```
=== Test Results ===
Request Per Second: 20
Concurrent Requests: 5
Duration: 10 seconds
Total Requests: 961
Successful Requests: 961
Failed Requests: 0
Success Rate: 100.00%
Throughput: 96.10 req/s
Average Duration: 0.0007s
Min Duration: 0.0002s
Max Duration: 0.0019s
Start Time: 2026-06-08T09:52:03.648636847+00:00
End Time: 2026-06-08T09:52:13.662825003+00:00


```json
{
    {
        "key": "id",
        "operator": "$like",
        "value": "TRACKER-25"
    }
}
```
=== Test Results ===
Request Per Second: 20
Concurrent Requests: 5
Duration: 10 seconds
Total Requests: 965
Successful Requests: 965
Failed Requests: 0
Success Rate: 100.00%
Throughput: 96.50 req/s
Average Duration: 0.0006s
Min Duration: 0.0002s
Max Duration: 0.0062s
Start Time: 2026-06-08T09:53:39.474048694+00:00
End Time: 2026-06-08T09:53:49.515725881+00:00